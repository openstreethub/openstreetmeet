use std::cmp::Ordering;
use std::collections::HashSet;
use std::num::NonZeroU8;

use thiserror::Error;

use crate::{
    AttemptId, AttemptTable, Declaration, Division, Entry, Inventory, Judgment, Lift, LiftRules,
    Mass, RankingFormula, Rules, Sex, WeightClass,
};

const ZERO: Mass = Mass::from_grams(0);

/// The reason the rules are refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RulesError {
    /// The ranking uses RIS, but the format does not have all four lifts.
    #[error("RIS needs all four lifts")]
    RisNeedsAllLifts,
    /// The minimum opener of a lift is negative.
    #[error("the minimum opener is negative")]
    NegativeOpener(Lift),
    /// The minimum jump of a lift is zero or negative.
    #[error("the minimum jump must be above zero")]
    NoJump(Lift),
    /// A record jump of a lift is zero or negative.
    #[error("the record jumps must be above zero")]
    NoRecordJump(Lift),
    /// A bodyweight tolerance is negative.
    #[error("a bodyweight tolerance is negative")]
    NegativeTolerance,
    /// The limit of a weight class is zero or negative.
    #[error("the limit of a weight class must be above zero")]
    EmptyWeightClass(Sex),
    /// The rules have no division.
    #[error("the meet needs at least one division")]
    NoDivision,
    /// Two divisions have the same name, ignoring case.
    #[error("two divisions have the same name")]
    DuplicateDivision,
}

/// Checks the rules of a meet.
///
/// Call it when the organizer edits the rules, before you pass them to a
/// [`Meet`](crate::Meet). Lifts outside the format are not checked.
///
/// # Errors
///
/// Returns the first problem found.
pub fn validate_rules(rules: &Rules) -> Result<(), RulesError> {
    if matches!(rules.ranking_formula, RankingFormula::Ris(_)) && !rules.format.is_full_total() {
        return Err(RulesError::RisNeedsAllLifts);
    }
    for &lift in rules.format.lifts() {
        validate_lift_rules(lift, &rules.lifts[lift])?;
    }
    if rules.upper_tolerance < ZERO || rules.lower_tolerance.is_some_and(|mass| mass < ZERO) {
        return Err(RulesError::NegativeTolerance);
    }
    for (&sex, classes) in &rules.weight_classes {
        if classes
            .iter()
            .any(|class| matches!(class, WeightClass::UpTo(limit) if limit <= ZERO))
        {
            return Err(RulesError::EmptyWeightClass(sex));
        }
    }
    validate_divisions(&rules.divisions)
}

fn validate_lift_rules(lift: Lift, rules: &LiftRules) -> Result<(), RulesError> {
    if rules.minimum_opener < ZERO {
        return Err(RulesError::NegativeOpener(lift));
    }
    if rules.minimum_jump <= ZERO {
        return Err(RulesError::NoJump(lift));
    }
    if rules.record_micro_jumps.iter().any(|&jump| jump <= ZERO) {
        return Err(RulesError::NoRecordJump(lift));
    }
    Ok(())
}

fn validate_divisions(divisions: &[Division]) -> Result<(), RulesError> {
    if divisions.is_empty() {
        return Err(RulesError::NoDivision);
    }
    let mut names = HashSet::new();
    let all_different = divisions
        .iter()
        .all(|division| names.insert(division.name.as_str().to_lowercase()));
    if all_different {
        Ok(())
    } else {
        Err(RulesError::DuplicateDivision)
    }
}

/// The reason an inventory is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum InventoryError {
    /// The weight of the bar is zero or negative.
    #[error("the weight of the bar must be above zero")]
    WeightlessBar,
    /// The weight of the collars is negative.
    #[error("the weight of the collars is negative")]
    NegativeCollars,
    /// The weight of a plate is zero or negative.
    #[error("the weight of a plate must be above zero")]
    WeightlessPlate,
}

/// Checks the bar and plates of a meet.
///
/// # Errors
///
/// Returns the first problem found.
pub fn validate_inventory(inventory: &Inventory) -> Result<(), InventoryError> {
    if inventory.bar.weight <= ZERO {
        return Err(InventoryError::WeightlessBar);
    }
    if inventory.bar.collars < ZERO {
        return Err(InventoryError::NegativeCollars);
    }
    let mut plates = inventory.plates.iter();
    if plates.any(|stock| stock.plate.weight <= ZERO) {
        return Err(InventoryError::WeightlessPlate);
    }
    Ok(())
}

/// The rule a refused declaration breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RuleViolation {
    /// The athlete is [out](crate::AthleteStatus::is_out).
    #[error("the athlete is out of the meet")]
    AthleteOut,
    /// The attempt is beyond the attempts allowed per lift.
    #[error("only {maximum} attempts per lift are allowed")]
    TooManyAttempts { maximum: NonZeroU8 },
    /// The attempt already has a result.
    #[error("the attempt is already judged")]
    AlreadyJudged,
    /// The athlete has no change left for the attempt.
    #[error("the attempt can be changed only {maximum} times")]
    TooManyChanges { maximum: usize },
    /// The load is below the minimum opener of the lift.
    #[error("the minimum opener is {} kg", .minimum.kg())]
    BelowMinimumOpener { minimum: Mass },
    /// The load is below one already lifted in the round, and the rules forbid it.
    #[error("the round has already reached {} kg", .heaviest.kg())]
    RoundDecrease { heaviest: Mass },
    /// The load is below the previous one, and the rules forbid it.
    #[error("the load cannot go below the previous {} kg", .previous.kg())]
    LoadDecrease { previous: Mass },
    /// The increase from the previous load is smaller than the minimum jump.
    #[error("the minimum jump is {} kg", .minimum.kg())]
    JumpTooSmall { minimum: Mass },
}

impl RuleViolation {
    /// Returns whether the head judge may accept the declaration anyway.
    #[must_use]
    pub const fn can_be_forced(&self) -> bool {
        !matches!(
            self,
            Self::AthleteOut | Self::TooManyAttempts { .. } | Self::AlreadyJudged
        )
    }
}

/// Checks that an athlete may declare a load for an attempt.
///
/// Compares the load with the last one declared for an earlier attempt of the
/// same lift, ignoring skipped attempts. The athlete may repeat that load or add
/// at least the minimum jump. A record attempt may also add one of the
/// [`record_micro_jumps`](crate::LiftRules::record_micro_jumps).
///
/// Refuses a load below one already judged for the same attempt number and lift
/// in the athlete's flight. Set [`Rules::round_decrease_allowed`] to accept it.
///
/// Counts a change each time the athlete declares the attempt again. Load
/// corrections do not count.
///
/// # Errors
///
/// Returns the first rule the declaration breaks.
pub fn validate_declaration(
    entries: &[Entry],
    attempts: &AttemptTable,
    rules: &Rules,
    declaration: Declaration,
) -> Result<(), RuleViolation> {
    let Declaration { attempt, load, .. } = declaration;
    if attempts.status(attempt.entry).is_out() {
        return Err(RuleViolation::AthleteOut);
    }
    if attempt.number > rules.attempts_per_lift {
        return Err(RuleViolation::TooManyAttempts {
            maximum: rules.attempts_per_lift,
        });
    }
    let current = attempts.get(attempt);
    if current.judgment.is_some() {
        return Err(RuleViolation::AlreadyJudged);
    }

    let lift_rules = &rules.lifts[attempt.lift];
    if let Some(&maximum) = lift_rules.change_limits.get(&attempt.number)
        && current.declarations > maximum
    {
        return Err(RuleViolation::TooManyChanges { maximum });
    }
    if load < lift_rules.minimum_opener {
        return Err(RuleViolation::BelowMinimumOpener {
            minimum: lift_rules.minimum_opener,
        });
    }

    if !rules.round_decrease_allowed
        && let Some(heaviest) = heaviest_in_round(entries, attempts, attempt)
        && load < heaviest
    {
        return Err(RuleViolation::RoundDecrease { heaviest });
    }

    let Some(previous) = attempts
        .previous_attempt(attempt)
        .and_then(|previous| previous.load)
    else {
        return Ok(());
    };
    let is_record_jump = || {
        declaration.targets_record
            && lift_rules
                .record_micro_jumps
                .iter()
                .any(|&jump| load == previous + jump)
    };
    match load.cmp(&previous) {
        Ordering::Less if !rules.decrease_allowed => Err(RuleViolation::LoadDecrease { previous }),
        Ordering::Greater if load < previous + lift_rules.minimum_jump && !is_record_jump() => {
            Err(RuleViolation::JumpTooSmall {
                minimum: lift_rules.minimum_jump,
            })
        }
        _ => Ok(()),
    }
}

fn heaviest_in_round(
    entries: &[Entry],
    attempts: &AttemptTable,
    attempt: AttemptId,
) -> Option<Mass> {
    let athlete = entries.iter().find(|entry| entry.id == attempt.entry)?;
    let flight = athlete.flight?;
    entries
        .iter()
        .filter(|entry| entry.flight == Some(flight))
        .map(|entry| {
            attempts.get(AttemptId {
                entry: entry.id,
                ..attempt
            })
        })
        .filter(|attempt| attempt.judgment.is_some())
        .filter_map(|attempt| attempt.load)
        .max()
}

/// An error returned when an athlete cannot skip an attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SkipError {
    /// The attempt already has a result.
    #[error("the attempt is already judged")]
    AlreadyJudged,
}

/// Checks that an athlete can skip an attempt, declared or not.
///
/// # Errors
///
/// Returns [`SkipError::AlreadyJudged`] if the attempt has a result.
pub fn validate_skip(attempts: &AttemptTable, attempt: AttemptId) -> Result<(), SkipError> {
    if attempts.get(attempt).judgment.is_some() {
        return Err(SkipError::AlreadyJudged);
    }
    Ok(())
}

/// An error returned when the table cannot correct a load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum LoadCorrectionError {
    /// The athlete skipped the attempt.
    #[error("the attempt is skipped")]
    Skipped,
}

/// Checks that the table can correct the load of an attempt.
///
/// To give a skipped attempt a load, record an
/// [`EventKind::Declared`](crate::EventKind::Declared) instead.
///
/// # Errors
///
/// Returns [`LoadCorrectionError::Skipped`] if the athlete skipped the attempt.
pub fn validate_load_correction(
    attempts: &AttemptTable,
    attempt: AttemptId,
) -> Result<(), LoadCorrectionError> {
    if attempts.get(attempt).skipped {
        return Err(LoadCorrectionError::Skipped);
    }
    Ok(())
}

/// An error returned when an athlete cannot appeal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum AppealError {
    /// The attempt is a good lift or is not judged yet.
    #[error("only a no lift can be appealed")]
    NothingToAppeal,
    /// The athlete has used all their appeals.
    #[error("the athlete has no appeal left")]
    NoAppealLeft,
}

/// Checks that an athlete can appeal the judgment of an attempt.
///
/// Does not check the referees' votes or the deadline. Ask the officials whether
/// the appeal is admissible.
///
/// # Errors
///
/// Returns [`AppealError::NothingToAppeal`] if the attempt is not a no lift, and
/// [`AppealError::NoAppealLeft`] if the athlete has used all their appeals.
pub fn validate_appeal(
    attempts: &AttemptTable,
    rules: &Rules,
    attempt: AttemptId,
) -> Result<(), AppealError> {
    if !matches!(
        attempts.get(attempt).judgment,
        Some(Judgment::NoLift { .. })
    ) {
        return Err(AppealError::NothingToAppeal);
    }
    if attempts.appeals_left(attempt.entry, rules) == 0 {
        return Err(AppealError::NoAppealLeft);
    }
    Ok(())
}
