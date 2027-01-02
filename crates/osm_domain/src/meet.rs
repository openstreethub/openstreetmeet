use std::collections::HashSet;
use std::num::{NonZeroU8, NonZeroU16};

use chrono::NaiveDate;
use serde::{Deserialize, Deserializer, Serialize, de};
use thiserror::Error;

use crate::{
    AttemptAction, AttemptTable, Bodyweight, Event, EventId, EventKind, Inventory, Mass,
    NonZeroMass, Rules, ShortText,
};

/// A Streetlifting meet.
///
/// The log of events is append-only. To fix a mistake, record an
/// [`AttemptAction::LoadCorrected`] or [`AttemptAction::JudgmentCorrected`].
///
/// # Examples
///
/// ```
/// use chrono::NaiveDate;
/// use osm_domain::{
///     Bar, Inventory, Mass, Meet, MeetDays, MeetDetails, NonZeroMass, ShortText, default_preset,
/// };
///
/// let day = NaiveDate::from_ymd_opt(2027, 5, 15).unwrap();
/// let details = MeetDetails {
///     name: ShortText::new("Open de Lyon")?,
///     days: MeetDays::new(day, day)?,
///     city: None,
///     country: None,
///     federation: None,
/// };
/// let inventory = Inventory {
///     bar: Bar {
///         weight: NonZeroMass::from_grams(20_000).unwrap(),
///         collars: Mass::from_grams(5_000),
///     },
///     plates: Vec::new(),
/// };
/// let mut meet = Meet::new(details, default_preset().rules, Vec::new(), inventory);
///
/// let mut rules = meet.rules().clone();
/// rules.appeals_per_athlete = 2;
/// meet.set_rules(rules)?;
///
/// assert_eq!(meet.rules().appeals_per_athlete, 2);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meet {
    /// General information about the meet.
    pub details: MeetDetails,
    /// The athletes entered in the meet.
    pub entries: Vec<Entry>,
    /// The bar and plates used to load the lifts.
    pub inventory: Inventory,
    #[serde(rename = "rules")]
    initial_rules: Rules,
    events: Vec<Event>,
}

impl Meet {
    /// Creates a meet with an empty log.
    #[must_use]
    pub const fn new(
        details: MeetDetails,
        rules: Rules,
        entries: Vec<Entry>,
        inventory: Inventory,
    ) -> Self {
        Self {
            details,
            entries,
            inventory,
            initial_rules: rules,
            events: Vec::new(),
        }
    }

    /// Returns the rules that currently apply.
    #[must_use]
    pub fn rules(&self) -> &Rules {
        self.events
            .iter()
            .filter_map(|event| match &event.kind {
                EventKind::RulesChanged { rules, .. } => Some((event.id, rules.as_ref())),
                _ => None,
            })
            .max_by_key(|&(id, _)| id)
            .map_or(&self.initial_rules, |(_, rules)| rules)
    }

    /// Returns the rules the meet starts with, before any recorded change.
    #[must_use]
    pub const fn initial_rules(&self) -> &Rules {
        &self.initial_rules
    }

    /// Replaces the rules of a meet that has not started.
    ///
    /// To change the rules after the start, record an
    /// [`EventKind::RulesChanged`].
    ///
    /// # Errors
    ///
    /// Returns [`MeetStarted`] if the meet [has started](Self::has_started).
    pub fn set_rules(&mut self, rules: Rules) -> Result<(), MeetStarted> {
        if self.has_started() {
            return Err(MeetStarted);
        }
        self.initial_rules = rules;
        Ok(())
    }

    /// Returns whether the meet has started.
    ///
    /// A meet starts with its first judged attempt or recorded rule change.
    #[must_use]
    pub fn has_started(&self) -> bool {
        self.events.iter().any(|event| {
            matches!(
                event.kind,
                EventKind::Attempt {
                    action: AttemptAction::Judged { .. },
                    ..
                } | EventKind::RulesChanged { .. }
            )
        })
    }

    /// Returns the log, in the order the events were recorded.
    #[must_use]
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Returns the id of the next event to record on a platform.
    ///
    /// The event replays after every event already in the log, whatever their
    /// platforms.
    #[must_use]
    pub fn next_event_id(&self, platform: PlatformNumber) -> EventId {
        let last = self.events.iter().map(|event| event.id.seq).max();
        EventId {
            seq: last.map_or(1, |seq| seq + 1),
            platform,
        }
    }

    /// Adds an event to the log.
    pub fn record(&mut self, event: Event) {
        self.events.push(event);
    }

    /// Computes the current state of every attempt.
    ///
    /// Raises a pending record attempt by the minimum jump when another athlete
    /// of the same platform, sex, weight class and division has already lifted
    /// its load for a record. The attempt keeps the raised load after the
    /// referees judge it. Lifts of disqualified athletes do not count.
    ///
    /// This replays the whole log, so reuse the result until the meet changes.
    #[must_use]
    pub fn attempts(&self) -> AttemptTable {
        AttemptTable::from_events(&self.entries, &self.initial_rules, &self.events)
    }
}

/// An error returned when replacing the rules of a meet that has started.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the meet has started: rule changes must be recorded")]
pub struct MeetStarted;

/// General information about a meet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeetDetails {
    pub name: ShortText,
    pub days: MeetDays,
    pub city: Option<ShortText>,
    pub country: Option<ShortText>,
    /// The federation that organizes the meet.
    pub federation: Option<ShortText>,
}

/// The days of a meet, from the first to the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MeetDays {
    first: NaiveDate,
    last: NaiveDate,
}

/// An error returned when creating [`MeetDays`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum MeetDaysError {
    /// The last day is before the first one.
    #[error("the last day of the meet is before the first one")]
    EndsBeforeStart,
    /// The meet lasts more than [`MeetDays::MAX`] days.
    #[error("the meet lasts more than {} days", MeetDays::MAX)]
    TooLong,
}

impl MeetDays {
    /// The maximum number of days.
    pub const MAX: i64 = 7;

    /// Creates the days of a meet.
    ///
    /// For a one-day meet, pass the same day twice.
    ///
    /// # Errors
    ///
    /// Returns an error if the last day is before the first one or if the meet
    /// is too long.
    pub fn new(first: NaiveDate, last: NaiveDate) -> Result<Self, MeetDaysError> {
        if last < first {
            return Err(MeetDaysError::EndsBeforeStart);
        }
        if (last - first).num_days() >= Self::MAX {
            return Err(MeetDaysError::TooLong);
        }
        Ok(Self { first, last })
    }

    /// Returns the first day.
    #[must_use]
    pub const fn first(self) -> NaiveDate {
        self.first
    }

    /// Returns the last day.
    #[must_use]
    pub const fn last(self) -> NaiveDate {
        self.last
    }
}

impl<'de> Deserialize<'de> for MeetDays {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            first: NaiveDate,
            last: NaiveDate,
        }

        let Fields { first, last } = Fields::deserialize(deserializer)?;
        Self::new(first, last).map_err(de::Error::custom)
    }
}

/// Identifies an athlete's entry in a meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EntryId(pub u32);

/// The sex category an athlete competes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Sex {
    M,
    F,
    Mx,
}

/// A bodyweight category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeightClass {
    /// Up to and including a bodyweight, such as -73 kg.
    UpTo(NonZeroMass),
    /// Above a bodyweight, such as +101 kg.
    Over(NonZeroMass),
}

/// The weight classes of a sex.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct WeightClasses(Vec<NonZeroMass>);

impl WeightClasses {
    /// Creates the classes separated by the given limits.
    ///
    /// Limits of 66 and 73 kg give the classes -66, -73 and +73. Pass them in any
    /// order, with or without duplicates. An empty list gives no classes.
    ///
    /// # Examples
    ///
    /// ```
    /// use osm_domain::{NonZeroMass, WeightClass, WeightClasses};
    ///
    /// let [light, heavy] = [66_000, 73_000].map(|grams| NonZeroMass::from_grams(grams).unwrap());
    /// let classes = WeightClasses::new([heavy, light]);
    ///
    /// assert!(classes.iter().eq([
    ///     WeightClass::UpTo(light),
    ///     WeightClass::UpTo(heavy),
    ///     WeightClass::Over(heavy),
    /// ]));
    /// ```
    #[must_use]
    pub fn new(limits: impl IntoIterator<Item = NonZeroMass>) -> Self {
        let mut limits: Vec<_> = limits.into_iter().collect();
        limits.sort_unstable();
        limits.dedup();
        Self(limits)
    }

    /// Returns the classes, from the lightest to the heaviest.
    pub fn iter(&self) -> impl Iterator<Item = WeightClass> {
        let open = self.0.last().copied().map(WeightClass::Over);
        self.0.iter().copied().map(WeightClass::UpTo).chain(open)
    }

    fn lower_limit(&self, class: WeightClass) -> Option<Mass> {
        match class {
            WeightClass::UpTo(limit) => self
                .0
                .iter()
                .rfind(|&&below| below < limit)
                .map(|below| below.get()),
            WeightClass::Over(limit) => Some(limit.get()),
        }
    }
}

impl<'de> Deserialize<'de> for WeightClasses {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::<NonZeroMass>::deserialize(deserializer).map(Self::new)
    }
}

/// A group of athletes ranked together, such as Open or Master.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Division {
    pub name: ShortText,
    /// The ages allowed in the division, or `None` if it has no age restriction.
    pub age: Option<AgeRange>,
}

/// The divisions of a meet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Divisions(Vec<Division>);

/// An error returned when creating [`Divisions`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum DivisionsError {
    /// There is no division.
    #[error("a meet needs at least one division")]
    Empty,
    /// Two divisions have the same name, ignoring case.
    #[error("two divisions have the same name")]
    DuplicateName,
}

impl Divisions {
    /// Creates the divisions of a meet, in the given order.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no division or if two of them have the same
    /// name.
    pub fn new(divisions: impl IntoIterator<Item = Division>) -> Result<Self, DivisionsError> {
        let divisions: Vec<_> = divisions.into_iter().collect();
        if divisions.is_empty() {
            return Err(DivisionsError::Empty);
        }
        let names: HashSet<_> = divisions
            .iter()
            .map(|division| division.name.as_str().to_lowercase())
            .collect();
        if names.len() < divisions.len() {
            return Err(DivisionsError::DuplicateName);
        }
        Ok(Self(divisions))
    }

    /// Returns the divisions, in order.
    #[must_use]
    pub fn as_slice(&self) -> &[Division] {
        &self.0
    }
}

impl<'de> Deserialize<'de> for Divisions {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(Vec::deserialize(deserializer)?).map_err(de::Error::custom)
    }
}

/// A range of ages, in years.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AgeRange {
    min: u8,
    max: Option<u8>,
}

/// An error returned when creating an [`AgeRange`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the maximum age must be greater than the minimum age")]
pub struct AgeRangeError;

impl AgeRange {
    /// Creates a range of ages from `min` up to, but not including, `max`.
    ///
    /// # Errors
    ///
    /// Returns an error if `max` is not greater than `min`.
    pub fn new(min: u8, max: Option<u8>) -> Result<Self, AgeRangeError> {
        if max.is_none_or(|max| min < max) {
            Ok(Self { min, max })
        } else {
            Err(AgeRangeError)
        }
    }

    /// Returns the minimum age, inclusive.
    #[must_use]
    pub const fn min(self) -> u8 {
        self.min
    }

    /// Returns the maximum age, exclusive, or `None` if there is no maximum.
    #[must_use]
    pub const fn max(self) -> Option<u8> {
        self.max
    }

    fn contains(self, age: u32) -> bool {
        age >= u32::from(self.min) && self.max.is_none_or(|max| age < u32::from(max))
    }
}

impl<'de> Deserialize<'de> for AgeRange {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            min: u8,
            max: Option<u8>,
        }

        let Fields { min, max } = Fields::deserialize(deserializer)?;
        Self::new(min, max).map_err(de::Error::custom)
    }
}

/// The number of a platform, starting at 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlatformNumber(NonZeroU16);

impl PlatformNumber {
    /// Creates a platform number, or returns `None` if `number` is zero.
    #[must_use]
    pub const fn new(number: u16) -> Option<Self> {
        match NonZeroU16::new(number) {
            Some(number) => Some(Self(number)),
            None => None,
        }
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0.get()
    }
}

/// A group of athletes who lift together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flight {
    /// The day of the meet, starting at 1.
    pub day: NonZeroU8,
    pub platform: PlatformNumber,
    pub letter: char,
}

/// An athlete's entry in a meet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: EntryId,
    pub name: ShortText,
    pub sex: Sex,
    pub date_of_birth: NaiveDate,
    pub weight_class: WeightClass,
    /// The name of the athlete's division.
    pub division: ShortText,
    /// Whether the athlete is a guest, which leaves them unranked in the meet.
    pub guest: bool,
    /// The weigh-in result, or `None` before the weigh-in.
    pub bodyweight: Option<Bodyweight>,
    /// The flight the athlete lifts in, or `None` if they have no flight yet.
    pub flight: Option<Flight>,
}

impl Entry {
    /// Returns whether the athlete's bodyweight is outside their weight class,
    /// tolerances included.
    ///
    /// Returns `false` before the weigh-in.
    #[must_use]
    pub fn is_out_of_class(&self, rules: &Rules) -> bool {
        self.bodyweight.is_some_and(|bodyweight| {
            self.is_too_heavy(bodyweight.get(), rules) || self.is_too_light(bodyweight.get(), rules)
        })
    }

    fn is_too_heavy(&self, bodyweight: Mass, rules: &Rules) -> bool {
        match self.weight_class {
            WeightClass::UpTo(limit) => bodyweight > limit.get() + rules.upper_tolerance,
            WeightClass::Over(_) => false,
        }
    }

    fn is_too_light(&self, bodyweight: Mass, rules: &Rules) -> bool {
        let lower_limit = rules
            .weight_classes
            .get(&self.sex)
            .and_then(|classes| classes.lower_limit(self.weight_class));
        match (lower_limit, rules.lower_tolerance) {
            (Some(limit), Some(tolerance)) => bodyweight + tolerance <= limit,
            _ => false,
        }
    }
}

/// The reason an entry does not fit the meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EntryError {
    /// The meet does not define the weight class for the athlete's sex.
    #[error("the meet has no such weight class for this sex")]
    UnknownWeightClass,
    /// The meet does not define the division.
    #[error("the meet has no such division")]
    UnknownDivision,
    /// The athlete's age is outside the age range of the division.
    #[error("the athlete's age is outside the age range of the division")]
    OutsideAgeRange,
    /// The athlete was born on or after the first day of the meet.
    #[error("the date of birth must be before the meet")]
    NotBornYet,
}

/// Checks an athlete's entry against the rules of the meet.
///
/// `meet_date` is the first day of the meet.
///
/// # Errors
///
/// Returns the first error found.
pub fn validate_entry(
    entry: &Entry,
    rules: &Rules,
    meet_date: NaiveDate,
) -> Result<(), EntryError> {
    if entry.date_of_birth >= meet_date {
        return Err(EntryError::NotBornYet);
    }
    let has_class = rules
        .weight_classes
        .get(&entry.sex)
        .is_some_and(|classes| classes.iter().any(|class| class == entry.weight_class));
    if !has_class {
        return Err(EntryError::UnknownWeightClass);
    }

    let division = rules
        .divisions
        .as_slice()
        .iter()
        .find(|division| division.name == entry.division)
        .ok_or(EntryError::UnknownDivision)?;
    let age = meet_date.years_since(entry.date_of_birth);
    let accepts_age = division
        .age
        .is_none_or(|range| age.is_some_and(|age| range.contains(age)));
    if accepts_age {
        Ok(())
    } else {
        Err(EntryError::OutsideAgeRange)
    }
}
