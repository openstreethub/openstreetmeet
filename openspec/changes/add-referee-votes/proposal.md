# Proposal

## Why

The app stores one result per attempt: the referees apply the voting rule
themselves and the table enters good lift or no lift. It cannot work out the
result from the votes, show the referees' lights, or check whether an appeal is
admissible.

Every organizer has their own voting rule. A federation may need one red or two,
with exceptions for some faults, and a local meet may have a single referee. The
rule must be data the organizer edits, like every other rule of the meet.

This change waits for the referee devices. Without them, the table would have to
type three votes for every attempt.

## What Changes

- A judgment can hold the votes of the referees.
- The rules hold the voting rule, and the organizer can edit each part of it:
  - one referee or three;
  - how many reds give a no lift, and another number for any reason that needs
    one;
  - whether a red needs a reason.
- The result is computed from the votes when the attempt is judged. A later rule
  change does not touch it. The table can still enter a result without votes.
- The FinalRep and FNSL presets fill the voting rule with their own values. The
  FNSL preset gets a "Chin height" reason for the pull, which it needs for its
  exception.

Out of scope: the referee devices, the screens that show the lights, and the
check of appeals against the votes. That check will only warn: the officials
decide whether an appeal is admissible.

## Capabilities

### New Capabilities

- `judging`: the referees' votes, the voting rule and the result they give.

### Modified Capabilities

- `competition-rules`: the FNSL preset offers "Chin height" for the pull.

## Open Questions

- FinalRep: in the squat, one red for lockout and one for depth, from two
  referees, is a no lift with the values of the preset. FR §4.2b saves an attempt
  only when one judge gives a red, but does not name this case. To confirm with a
  FinalRep head judge.

## Impact

- `osm_domain`: judgments, rules and presets.
- `add-desktop-poc`: the meet setup page edits the voting rule.
- `add-referee-devices`: one or three positions, and a red without a reason when
  the rules allow it.
- Competition files saved before this change hold no votes and no voting rule, and
  must still open.
