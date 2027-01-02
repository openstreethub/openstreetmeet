# Proposal

## Why

The people who run a meet are volunteers, often using the app for the first
time that day. They need a guide that takes them from installing the app to
exporting results, and that they can still read in a venue with no internet.

## What Changes

- New static site `apps/docs`, served at docs.openstreetmeet.org, with a guide
  in the order of a meet:
  1. Install the app, including the system warnings for unsigned installers
  2. Create the meet: preset, rules, classes, divisions, plates
  3. Register athletes, by hand or from CSV
  4. Weigh-in, openers and flights
  5. Run the scoring table, with passes, withdrawals and disqualifications
  6. Fix a mistake: corrections, retakes, appeals and jury overrides
  7. Run two platforms, one computer each, and merge their files
  8. Backups, the second backup folder, and how to recover after a crash
  9. Results and export to OpenStreetlifting, with guests and athletes who refuse
     publication
- A quick start page that runs a small practice meet from start to finish.
- Search, and a printable version of the whole guide to take to the venue.
- English and French. A page not yet translated shows in English with a notice.
- openstreetmeet.org links to the guide.

The guide ships in two languages while the app ships in five, because each
translated page has to be updated with every change to the app. German, Italian
and Polish can be added page by page later.

Out of scope: developer documentation, a guide per app version, videos, and
opening the guide from inside the app.

## Capabilities

### New Capabilities

- `user-guide`: what the guide covers, its languages, search and offline use.

### Modified Capabilities

None.

## Impact

- New `apps/docs`, reusing the toolchain, CI and hosting of `add-website`,
  whose group 1 comes first.
- Each chapter describes screens of `add-desktop-poc` and is written once its
  screens exist.
- Features added later, such as timers or referee devices, update the guide in
  their own change.
