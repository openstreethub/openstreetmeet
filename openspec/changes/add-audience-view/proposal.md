# Proposal

## Why

The scoring table screen is made for the officials: it shows buttons, history and
refusals. The audience, the athletes and the coaches need a screen they can read
from the back of the room.

## What Changes

- A second window shows the audience view on a projector or TV plugged into the
  computer. It needs no network.
- It shows the current lifter, the next lifters, the result of the attempt and
  the provisional standings. A result stays 5 seconds, which the organizer can
  change.
- It shows each athlete's weight class and never their bodyweight.
- The table can replace it with a break screen.

Out of scope: opening the view from another device (`add-lan-server`), the stream
overlay (`add-stream-overlay`), logos and themes.

## Capabilities

### New Capabilities

- `audience-view`: what the audience sees, and how the table controls it.

### Modified Capabilities

None.

## Impact

- `apps/desktop`: a second window. Depends on `add-desktop-poc` and
  `add-provisional-standings`.
