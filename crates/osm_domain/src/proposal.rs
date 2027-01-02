use crate::{AttemptId, AttemptTable, Judgment, Mass, Rules};

/// Returns a suggested load for an undeclared attempt.
///
/// This is the load of the last attempt declared before it, plus the minimum
/// jump if that attempt was a good lift. Returns `None` if the attempt is
/// already declared or skipped, is beyond [`Rules::attempts_per_lift`], or has no
/// judged attempt to follow, or if the athlete is
/// [out](crate::AthleteStatus::is_out).
#[must_use]
pub fn proposed_load(attempts: &AttemptTable, rules: &Rules, attempt: AttemptId) -> Option<Mass> {
    if attempts.status(attempt.entry).is_out() {
        return None;
    }
    let current = attempts.get(attempt);
    if attempt.number > rules.attempts_per_lift || current.load.is_some() || current.skipped {
        return None;
    }
    let previous = attempts.previous_attempt(attempt)?;
    let load = previous.load?;
    match previous.judgment? {
        Judgment::GoodLift => Some(load + rules.lifts[attempt.lift].minimum_jump.get()),
        Judgment::NoLift { .. } => Some(load),
    }
}
