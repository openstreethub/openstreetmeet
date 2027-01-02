# Proposal

## Why

Meets are streamed with OBS, and someone retypes the lifter, the load and the
result by hand on top of the video.

## What Changes

- The app serves a transparent page that OBS adds as a browser source.
- The page has parts that can each be shown or hidden: current attempt, result,
  standings, next lifters.
- The organizer can choose a main color and add a logo.
- OBS opens it with a link made in the app, since it cannot type a join code.

Out of scope: controlling OBS, video replay, sending the stream, custom styles, a
delay to match a delayed video.

## Capabilities

### New Capabilities

- `stream-overlay`: the page shown on top of the stream.

### Modified Capabilities

None.

## Impact

- Depends on `add-lan-server`. OBS can run on the same computer as the app
  or on another one of the network.
