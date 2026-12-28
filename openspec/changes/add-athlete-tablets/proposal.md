# Proposal

## Why

After each attempt, athletes queue at the table to give their next load, and the
table types it while running the platform. A shared tablet near the platform lets
athletes enter it themselves.

## What Changes

- A tablet joins with a new athlete tablet role, approved by the table.
- An athlete, or their coach with the athlete's code, picks the name, types the
  4-digit code and declares, changes or passes the next attempt. The code replaces
  the QR code of FinalRep (FR §5c), since a browser needs HTTPS to use the camera.
- The tablet is optional. Without it, the table types every load.
- The same checks as at the table apply. Only the table can force a refused load.

Out of scope: athletes' own phones, which would open the network to everyone;
scanning a QR code with the tablet, which browsers allow only on encrypted pages;
changing openers.

## Capabilities

### New Capabilities

- `athlete-declarations`: athletes declaring their attempts on a shared tablet.

### Modified Capabilities

None.

## Impact

- Depends on `add-lan-server`, `add-withdrawals` and `add-attempt-timers`.
- The weigh-in page gives each athlete their code.
