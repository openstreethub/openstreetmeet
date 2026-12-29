# Design

## Context

`AttemptTable` maps each attempt to its state and is folded from the event log.
It holds nothing about the athlete as a whole. The lifting order and rankings
read only this table, the entries and the rules, and the declaration checks run
before an event is recorded. See `proposal.md` for the motivation.

## Goals / Non-Goals

**Goals:**

- Withdrawal and disqualification can be reversed without losing a declaration.
- The signatures of `lifting_order`, `class_places` and `validate_declaration`
  stay the same.

**Non-Goals:**

- Changing the load of a record attempt already judged when the athlete whose lift
  raised it is disqualified.

## Decisions

**A skip belongs to the attempt.** An `AttemptSkipped { attempt }` event clears
the load and the record flag, and sets `skipped` on `Attempt`; the next
declaration clears `skipped`.
Without the flag, a skipped attempt would look undeclared and get a proposed
load. `previous_attempt` already ignores attempts without a load, so it needs no
change. Alternative: a judgment `Skipped`; rejected, nobody judged the attempt
and every match on judgments would have to exclude it.

**Withdrawal and disqualification belong to the athlete.** `AttemptTable` gains
a map from `EntryId` to a status holding two independent values: withdrawn, and
disqualified. An athlete can withdraw and then be disqualified, and reversing one
must not clear the other. Alternative: a field on `Entry`; rejected, entries are
not in the log, so the change would leave no history.

**Declarations are hidden, not deleted.** The fold keeps the loads of an athlete
who is out. The lifting order leaves the athlete out, so reversing the event
restores their loads with no other work. Alternative: skip every remaining
attempt; rejected, reversing would lose the loads.

**Events.** `Withdrawn { entry, reason: Option<String> }`,
`WithdrawalReversed { entry }`, `Disqualified { entry, decision: Override }` and
`DisqualificationReversed { entry, decision: Override }`. `Override` already
requires a name and a reason.

**One suffix per meaning.** `…Corrected` replaces a mistyped value, `…Reversed`
cancels an earlier event and brings back what was there before, and `…Forced` or
`…Overridden` is an official going against the normal result. Alternative: one
`Reversed { event }` for every event; rejected, only two events need it, and the
name and reason would no longer be required by the type.

**`total` returns `None` for a disqualified athlete.** Rankings use it, so they
need no check of their own. `best_lift` still returns the lifts for display.

**Records of a disqualified athlete.** `raised_load` skips the lifts of athletes
who are disqualified. Pending raises are computed at the end of the fold, so a
disqualification undoes them and a reversal brings them back. A judged attempt
keeps its load, as after a corrected judgment.

**Refusals.** `validate_declaration` gains `RuleViolation::AthleteOut`, which the
head judge cannot force: the withdrawal or disqualification must be reversed
first. A new `validate_skip` refuses a judged attempt, and a new
`validate_load_correction` refuses a skipped one.

**Declaring after a skip counts as a change.** `attempts` counts every explicit
declaration after the first one, as the `attempts` spec already requires. The skip
itself does not count.

## Risks / Trade-offs

- [A 3rd squat is skipped by mistake when the athlete has no change left] → The
  head judge can force the declaration, with a name and a reason.
- [A withdrawal is reversed after the round has gone past the athlete's load] → The
  load is restored as it was, without a new check. The athlete comes first in the
  order, and the table declares again or skips. Too rare for a rule of its own.
- [An athlete is withdrawn on one platform's laptop and restored on another's] →
  Events replay by platform, so the result may be wrong. This is the merge
  question already open in `add-desktop-poc`, task 2.4.
