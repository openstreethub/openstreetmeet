use std::cmp::Ordering;
use std::num::NonZeroU8;

use thiserror::Error;

use crate::{AttemptId, AttemptTable, Declaration, Entry, Judgment, Mass, RankingFormula, Rules};

/// The reason the rules do not fit together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RulesError {
    /// The ranking uses RIS, but the format does not have all four lifts.
    #[error("RIS needs all four lifts")]
    RisNeedsAllLifts,
}

/// Checks that the rules fit together.
///
/// Call it when the organizer edits the rules, before you pass them to a
/// [`Meet`](crate::Meet).
///
/// # Errors
///
/// Returns [`RulesError::RisNeedsAllLifts`] if the rules rank by
/// [`RankingFormula::Ris`] without all four lifts.
pub fn validate_rules(rules: &Rules) -> Result<(), RulesError> {
    match rules.ranking_formula {
        RankingFormula::Ris(_) if !rules.format.is_full_total() => {
            Err(RulesError::RisNeedsAllLifts)
        }
        _ => Ok(()),
    }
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
    attempt: AttemptId,
    declaration: Declaration,
) -> Result<(), RuleViolation> {
    let load = declaration.load;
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
                .any(|&jump| load == previous + jump.get())
    };
    match load.cmp(&previous) {
        Ordering::Less if !rules.decrease_allowed => Err(RuleViolation::LoadDecrease { previous }),
        Ordering::Greater
            if load < previous + lift_rules.minimum_jump.get() && !is_record_jump() =>
        {
            Err(RuleViolation::JumpTooSmall {
                minimum: lift_rules.minimum_jump.get(),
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
/// [`AttemptAction::Declared`](crate::AttemptAction::Declared) instead.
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
