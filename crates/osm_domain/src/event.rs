use std::collections::HashMap;
use std::num::NonZeroU8;

use serde::{Deserialize, Deserializer, Serialize, de};
use thiserror::Error;

use crate::record::raised_load;
use crate::{Entry, EntryId, Format, Lift, Mass, PlatformNumber, Rules};

/// Identifies one attempt of an athlete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttemptId {
    pub entry: EntryId,
    pub lift: Lift,
    /// The attempt number, starting at 1.
    pub number: NonZeroU8,
}

/// Identifies an event across all platforms of a meet.
///
/// Events replay in id order: by sequence number, then platform. Call
/// [`Meet::next_event_id`](crate::Meet::next_event_id) to create one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventId {
    /// A number greater than that of every event in the log when this one was
    /// recorded.
    pub seq: u32,
    pub platform: PlatformNumber,
}

/// The result of a judged attempt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Judgment {
    GoodLift,
    NoLift {
        /// Why the referees refused the attempt.
        reason: Option<String>,
    },
}

/// An entry in the log of a meet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub id: EventId,
    /// Milliseconds since the Unix epoch.
    pub timestamp_ms: i64,
    pub kind: EventKind,
}

/// A load an athlete asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declaration {
    pub load: Mass,
    /// Whether the athlete goes for a record.
    pub targets_record: bool,
}

/// An official's decision, with the reason for it.
///
/// # Examples
///
/// ```
/// use osm_domain::{Override, OverrideError};
///
/// let decision = Override::new("Dupont", "Loaders announced the wrong load")?;
/// assert_eq!(decision.official(), "Dupont");
///
/// assert_eq!(Override::new("Dupont", ""), Err(OverrideError::MissingReason));
/// # Ok::<(), OverrideError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Override {
    official: String,
    reason: String,
}

/// An error returned when an [`Override`] is incomplete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum OverrideError {
    /// The name of the official is blank.
    #[error("the name of the official is missing")]
    MissingOfficial,
    /// The reason is blank.
    #[error("the reason is missing")]
    MissingReason,
}

impl Override {
    /// Creates an override from the official's name and their reason.
    ///
    /// # Errors
    ///
    /// Returns an error if the name or the reason is blank.
    pub fn new(
        official: impl Into<String>,
        reason: impl Into<String>,
    ) -> Result<Self, OverrideError> {
        let (official, reason) = (official.into(), reason.into());
        if official.trim().is_empty() {
            return Err(OverrideError::MissingOfficial);
        }
        if reason.trim().is_empty() {
            return Err(OverrideError::MissingReason);
        }
        Ok(Self { official, reason })
    }

    /// Returns the name of the official.
    #[must_use]
    pub fn official(&self) -> &str {
        &self.official
    }

    /// Returns the reason given by the official.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }
}

impl<'de> Deserialize<'de> for Override {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            official: String,
            reason: String,
        }

        let Fields { official, reason } = Fields::deserialize(deserializer)?;
        Self::new(official, reason).map_err(de::Error::custom)
    }
}

/// What happened in an [`Event`], and to what.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum EventKind {
    /// Something happened to an attempt.
    Attempt {
        id: AttemptId,
        action: AttemptAction,
    },
    /// Something happened to an athlete.
    Athlete {
        entry: EntryId,
        action: AthleteAction,
    },
    /// The organizer changed the rules during the meet.
    RulesChanged {
        /// The complete rules from now on.
        rules: Box<Rules>,
        decision: Override,
    },
}

/// What happened to an attempt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum AttemptAction {
    /// The athlete declared or changed a load.
    Declared(Declaration),
    /// The head judge accepted a declaration that breaks the rules.
    DeclarationForced {
        declaration: Declaration,
        decision: Override,
    },
    /// The table fixed a mistyped load.
    LoadCorrected { load: Mass },
    /// The athlete skipped the attempt.
    ///
    /// To undo it, record an [`AttemptAction::Declared`] for the same attempt.
    Skipped,
    /// The referees judged the attempt.
    Judged { judgment: Judgment },
    /// The table fixed a mistyped judgment.
    JudgmentCorrected { judgment: Judgment },
    /// The officials let the athlete take the attempt again, for example after
    /// a loading error. The attempt keeps its load and waits for a new judgment.
    RetakeGranted { decision: Override },
    /// The jury ruled on an athlete's appeal against a no lift.
    Appealed {
        /// Whether the attempt becomes a good lift.
        granted: bool,
    },
    /// The jury changed a judgment without an appeal.
    JudgmentOverridden {
        judgment: Judgment,
        decision: Override,
    },
}

/// What happened to an athlete.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum AthleteAction {
    /// The athlete stopped competing, for example because of an injury.
    ///
    /// To reverse it, record an [`AthleteAction::WithdrawalReversed`].
    Withdrawn { reason: Option<String> },
    /// The table reversed a withdrawal. The athlete keeps the loads they declared.
    WithdrawalReversed,
    /// The officials disqualified the athlete.
    ///
    /// To reverse it, record an [`AthleteAction::DisqualificationReversed`].
    Disqualified { decision: Override },
    /// The officials reversed a disqualification.
    DisqualificationReversed { decision: Override },
}

impl EventKind {
    /// Returns the athlete's entry, or `None` if the event is about the whole meet.
    #[must_use]
    pub const fn entry(&self) -> Option<EntryId> {
        match self {
            Self::Declared(declaration) | Self::DeclarationForced { declaration, .. } => {
                Some(declaration.attempt.entry)
            }
            Self::LoadCorrected { attempt, .. }
            | Self::AttemptSkipped { attempt }
            | Self::Judged { attempt, .. }
            | Self::JudgmentCorrected { attempt, .. }
            | Self::RetakeGranted { attempt, .. }
            | Self::Appealed { attempt, .. }
            | Self::JudgmentOverridden { attempt, .. } => Some(attempt.entry),
            Self::Withdrawn { entry, .. }
            | Self::WithdrawalReversed { entry }
            | Self::Disqualified { entry, .. }
            | Self::DisqualificationReversed { entry, .. } => Some(*entry),
            Self::RulesChanged { .. } => None,
        }
    }
}

/// The current state of an attempt.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attempt {
    /// The added load, or `None` if the athlete has not declared one or skipped
    /// the attempt.
    pub load: Option<Mass>,
    /// Whether the athlete goes for a record.
    pub targets_record: bool,
    /// Whether the athlete skipped the attempt.
    pub skipped: bool,
    /// How many times the athlete declared a load.
    pub declarations: usize,
    /// The result, or `None` if the referees have not judged the attempt.
    pub judgment: Option<Judgment>,
    /// The event that first judged the attempt. Corrections do not change it.
    pub judged_at: Option<EventId>,
    /// The number of appeals the jury rejected.
    pub rejected_appeals: usize,
    /// Whether the jury reversed an earlier attempt since the last declaration.
    ///
    /// Ask the athlete whether they want to change their load. It stays valid if
    /// they keep it.
    pub needs_review: bool,
}

/// Whether an athlete is still competing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AthleteStatus {
    /// Whether the athlete withdrew from the meet.
    pub withdrawn: bool,
    /// Whether the officials disqualified the athlete.
    pub disqualified: bool,
}

impl AthleteStatus {
    /// Returns whether the athlete can no longer lift.
    #[must_use]
    pub const fn is_out(self) -> bool {
        self.withdrawn || self.disqualified
    }
}

/// The current state of every attempt and athlete of a meet.
///
/// Call [`Meet::attempts`](crate::Meet::attempts) to compute it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttemptTable {
    attempts: HashMap<AttemptId, Attempt>,
    athletes: HashMap<EntryId, AthleteStatus>,
}

impl AttemptTable {
    pub(crate) fn from_events(entries: &[Entry], initial_rules: &Rules, events: &[Event]) -> Self {
        let mut events: Vec<_> = events.iter().collect();
        events.sort_unstable_by_key(|event| event.id);

        let mut table = Self::default();
        let mut current_rules = initial_rules;
        for event in events {
            match &event.kind {
                EventKind::Attempt { id, action } => {
                    table.apply_to_attempt(entries, current_rules, event.id, *id, action);
                }
                EventKind::Athlete { entry, action } => table.apply_to_athlete(*entry, action),
                EventKind::RulesChanged { rules, .. } => current_rules = rules,
            }
        }
        table.raise_pending_records(entries, current_rules);
        table
    }

    fn apply_to_attempt(
        &mut self,
        entries: &[Entry],
        rules: &Rules,
        event: EventId,
        id: AttemptId,
        action: &AttemptAction,
    ) {
        let attempt = self.attempts.entry(id).or_default();
        match action {
            AttemptAction::Declared(declaration)
            | AttemptAction::DeclarationForced { declaration, .. } => {
                attempt.load = Some(declaration.load);
                attempt.targets_record = declaration.targets_record;
                attempt.skipped = false;
                attempt.declarations += 1;
                attempt.needs_review = false;
            }
            AttemptAction::LoadCorrected { load } => attempt.load = Some(*load),
            AttemptAction::Skipped => {
                attempt.load = None;
                attempt.targets_record = false;
                attempt.skipped = true;
                attempt.needs_review = false;
            }
            AttemptAction::Judged { judgment } => {
                let load = raised_load(entries, rules, self, id);
                let attempt = self.attempts.entry(id).or_default();
                if attempt.judgment.is_none() {
                    attempt.load = load;
                }
                attempt.judgment = Some(judgment.clone());
                attempt.judged_at.get_or_insert(event);
                attempt.needs_review = false;
            }
            AttemptAction::JudgmentCorrected { judgment } => {
                attempt.judgment = Some(judgment.clone());
            }
            AttemptAction::RetakeGranted { .. } => {
                attempt.judgment = None;
                attempt.judged_at = None;
            }
            AttemptAction::Appealed { granted: true } => {
                self.apply_ruling(id, Judgment::GoodLift);
            }
            AttemptAction::Appealed { granted: false } => attempt.rejected_appeals += 1,
            AttemptAction::JudgmentOverridden { judgment, .. } => {
                self.apply_ruling(id, judgment.clone());
            }
        }
    }

    fn apply_to_athlete(&mut self, entry: EntryId, action: &AthleteAction) {
        let status = self.athletes.entry(entry).or_default();
        match action {
            AthleteAction::Withdrawn { .. } => status.withdrawn = true,
            AthleteAction::WithdrawalReversed => status.withdrawn = false,
            AthleteAction::Disqualified { .. } => status.disqualified = true,
            AthleteAction::DisqualificationReversed { .. } => status.disqualified = false,
        }
    }

    fn apply_ruling(&mut self, id: AttemptId, ruling: Judgment) {
        let attempt = self.attempts.entry(id).or_default();
        let was_good = attempt.judgment == Some(Judgment::GoodLift);
        let is_good = ruling == Judgment::GoodLift;
        attempt.judgment = Some(ruling);

        if was_good != is_good
            && let Some(next) = self.next_declared(id)
            && next.judgment.is_none()
        {
            next.needs_review = true;
        }
    }

    fn next_declared(&mut self, id: AttemptId) -> Option<&mut Attempt> {
        self.attempts
            .iter_mut()
            .filter(|(other, attempt)| {
                other.entry == id.entry
                    && other.lift == id.lift
                    && other.number > id.number
                    && attempt.load.is_some()
            })
            .min_by_key(|(other, _)| other.number)
            .map(|(_, attempt)| attempt)
    }

    fn raise_pending_records(&mut self, entries: &[Entry], rules: &Rules) {
        let raised: Vec<_> = self
            .attempts
            .iter()
            .filter(|(_, attempt)| attempt.judgment.is_none())
            .map(|(&id, _)| (id, raised_load(entries, rules, self, id)))
            .collect();
        for (id, load) in raised {
            self.attempts.entry(id).or_default().load = load;
        }
    }

    /// Returns the state of an attempt.
    #[must_use]
    pub fn get(&self, id: AttemptId) -> Attempt {
        self.attempts.get(&id).cloned().unwrap_or_default()
    }

    /// Returns whether an athlete is still competing.
    #[must_use]
    pub fn status(&self, entry: EntryId) -> AthleteStatus {
        self.athletes.get(&entry).copied().unwrap_or_default()
    }

    pub(crate) fn previous_attempt(&self, attempt: AttemptId) -> Option<Attempt> {
        (1..attempt.number.get())
            .rev()
            .filter_map(NonZeroU8::new)
            .map(|number| self.get(AttemptId { number, ..attempt }))
            .find(|attempt| attempt.load.is_some())
    }

    pub(crate) fn record_lifts(&self, lift: Lift) -> impl Iterator<Item = (EntryId, Mass)> {
        self.attempts
            .iter()
            .filter(move |(id, attempt)| {
                id.lift == lift
                    && attempt.targets_record
                    && attempt.judgment == Some(Judgment::GoodLift)
                    && !self.status(id.entry).disqualified
            })
            .filter_map(|(id, attempt)| Some((id.entry, attempt.load?)))
    }

    /// Returns the heaviest good attempt of an athlete in a lift.
    #[must_use]
    pub fn best_lift(&self, entry: EntryId, lift: Lift) -> Option<Mass> {
        self.good_lifts(entry, lift)
            .filter_map(|attempt| attempt.load)
            .max()
    }

    /// Returns the total of an athlete, or `None` if a lift has no good attempt
    /// or the athlete is disqualified.
    #[must_use]
    pub fn total(&self, entry: EntryId, format: &Format) -> Option<Mass> {
        if self.status(entry).disqualified {
            return None;
        }
        format
            .lifts()
            .iter()
            .map(|&lift| self.best_lift(entry, lift))
            .sum()
    }

    /// Returns the number of appeals an athlete has left.
    ///
    /// An athlete loses an appeal only when the jury rejects it.
    #[must_use]
    pub fn appeals_left(&self, entry: EntryId, rules: &Rules) -> usize {
        let rejected: usize = self
            .attempts
            .iter()
            .filter(|(id, _)| id.entry == entry)
            .map(|(_, attempt)| attempt.rejected_appeals)
            .sum();
        rules.appeals_per_athlete.saturating_sub(rejected)
    }

    pub(crate) fn total_reached_at(&self, entry: EntryId, format: &Format) -> Option<EventId> {
        format
            .lifts()
            .iter()
            .filter_map(|&lift| self.best_lift_reached_at(entry, lift))
            .max()
    }

    fn best_lift_reached_at(&self, entry: EntryId, lift: Lift) -> Option<EventId> {
        let best = self.best_lift(entry, lift)?;
        self.good_lifts(entry, lift)
            .filter(|attempt| attempt.load == Some(best))
            .filter_map(|attempt| attempt.judged_at)
            .min()
    }

    fn good_lifts(&self, entry: EntryId, lift: Lift) -> impl Iterator<Item = &Attempt> {
        self.attempts
            .iter()
            .filter(move |(id, attempt)| {
                id.entry == entry && id.lift == lift && attempt.judgment == Some(Judgment::GoodLift)
            })
            .map(|(_, attempt)| attempt)
    }
}
