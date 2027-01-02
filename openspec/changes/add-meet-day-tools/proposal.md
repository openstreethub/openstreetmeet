# Proposal

## Why

Volunteers discover the app on the day of the meet, and a broken computer leaves
them with nothing. They need a way to practice before, and paper to fall back on.

## What Changes

- The app prints flight sheets to continue the meet by hand, and results. The sheets
  have one layout, which follows the lifts and attempts of the meet.
- The app can start a rehearsal: a meet with invented athletes, clearly marked,
  that cannot be mixed up with a real one.

Out of scope: certificates, the layouts of federations, reading filled sheets back
into the app.

## Capabilities

### New Capabilities

- `printed-sheets`: flight sheets and results on paper.
- `rehearsal`: practicing on an invented meet.

### Modified Capabilities

None.

## Impact

- `apps/desktop`. Depends on `add-desktop-poc`.
