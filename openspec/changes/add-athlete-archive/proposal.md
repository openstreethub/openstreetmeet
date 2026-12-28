# Proposal

## Why

Searching OpenStreetLifting needs internet, but registrations are often finished
at the venue, without it.

## What Changes

- The app downloads the full archive that OpenStreetLifting plans to publish, keeps
  what the athlete search needs, and searches it offline.
- The app shows the date of the archive and replaces it when online, so athletes
  who asked for removal disappear. It warns when the archive is older than 30 days.

OpenStreetLifting stays read-only: nothing is sent to it.

Out of scope: telling when a load beats the best known result, which can come in a
later change; showing an athlete's results.

## Capabilities

### New Capabilities

- `athlete-archive`: the downloaded OpenStreetLifting athletes and their search
  offline.

### Modified Capabilities

None.

## Open Questions

- What is the format of the full download, and does it hold the slug of each
  athlete? To check once OpenStreetLifting publishes it.

## Impact

- **Waits for the full download of OpenStreetLifting.** Its documentation announces
  it, but it is not available yet. The search API returns a limited number of
  athletes per request, so it is not a way to download the archive.
- `apps/desktop`: registration. Depends on `add-desktop-poc`.
