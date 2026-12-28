# Proposal

## Why

Officials time the start of each attempt, the declarations and the rest between
attempts by hand. The durations differ between federations and local meets, so
they must be configurable.

## What Changes

- The rules hold four durations, each optional: time to start an attempt, time to
  declare the next one, rest between attempts, and rest between lifts.
- The app runs the timers and shows when one has ended. A timer never judges an
  attempt and never declares a load by itself.
- When the time to declare ends, the table accepts the proposed load with one key.
- A load declared or changed after that time shows a warning, and the table decides.
  The rules can keep an attempt open until the athlete is called.
- The audience view shows the start timer, unless the organizer turns it off.
- The FinalRep and FNSL presets hold their durations.

Out of scope: the deadline to change an opener before the flight, and the time to
leave the platform.

## Capabilities

### New Capabilities

- `timers`: the configurable durations and what happens when they end.

### Modified Capabilities

None.

## Open Questions

- Should the front referee's device also start the start timer? To decide in
  `add-referee-devices`; here only the table starts it.

## Impact

- `osm_domain`: rules and presets. The crate reads no clock: the app gives it the
  time.
- `apps/desktop`: scoring table and audience view. The countdown for the audience
  needs `add-audience-view`.
- Competition files saved before this change hold no durations and must still
  open, with every timer off.
