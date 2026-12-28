# Proposal

## Why

Referees show cards that the table reads and types. With a device each, their
votes reach the table directly, stay secret until everyone has voted, and give the
reason of each red.

## What Changes

- The referees of the meet, one or three, join with a phone or tablet each.
- Each referee votes white, or red with a reason when the rules require one. Votes
  stay hidden until all are in.
- When the last vote arrives, the app works out the result with the voting rule of
  the meet, records it and shows it to everyone at once. The table can correct it or
  ask for a new vote.
- The table can always judge by hand.
- The front referee can start the start timer.
- When the votes make an appeal inadmissible, the app warns and the officials
  decide.

Out of scope: dedicated hardware buttons, jury devices, video replay.

## Capabilities

### New Capabilities

- `referee-devices`: voting from the referees' own devices, and the result it gives.

### Modified Capabilities

None.

## Decisions

- **Result shown at once.** It works like referee lights. A wrong vote is then public
  before it is corrected. Alternative: the table confirms first; rejected, it adds a
  delay to every attempt.

## Impact

- Depends on `add-referee-votes`, which holds the votes and the voting rule, on
  `add-lan-server`, and on `add-attempt-timers` for the start timer.
- The audience view, the speaker view and the overlay show the votes.
