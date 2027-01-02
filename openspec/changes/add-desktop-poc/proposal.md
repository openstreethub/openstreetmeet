# Proposal

## Why

The `osm_domain` crate (change `add-core-domain`) computes everything but cannot run a
meet: volunteers need a window to set up the competition, register and weigh
athletes, run the scoring table and export results, with no internet and no data
loss. This change delivers phase 1 of the roadmap: a single-platform meet run
end to end on one computer.

## What Changes

- Tauri desktop app `apps/desktop` (Rust commands + Svelte 5 UI with the
  OpenStreetlifting design system), for Windows, macOS and Linux.
- One competition file per meet: versioned JSON, written atomically on every
  event, with timestamped backups, an optional second backup folder and
  migrations on open. A file opens in one window at a time.
- Pages: meet setup (preset, rules, classes, divisions, plates, platform
  number), registration (manual, CSV import, OpenStreetlifting search when
  online), weigh-in (bodyweight, openers,
  setup heights, flights), scoring table with a preview of the next flight,
  results.
- Merge of another platform's competition file by event log, refused on a
  platform number clash, a different meet, or an athlete recorded in both files.
- Results export, if the organizer agrees, as a zip of the files
  OpenStreetlifting imports, sent by email. The app never uploads anything. An
  athlete can refuse to have their name published.
- i18n in en, fr, de, it, pl; kg or lb display (values stay entered and stored
  in kg).

Out of scope: LAN server, loader and attempt-board pages, OBS overlay, attempt
timers, referee devices, Mx athletes, pound plates, end-to-end UI test driver.

## Capabilities

### New Capabilities

- `competition-file`: how a meet is saved, backed up, migrated and merged.
- `registration`: adding athletes by hand, from CSV, or from OpenStreetlifting.
- `weigh-in`: recording bodyweight and pre-lift data, assigning flights.
- `scoring-table`: the screen that declares and judges attempts, and records
  appeals and jury overrides, during the meet.
- `results-export`: results page, and files for OpenStreetlifting.
- `localization`: languages and units shown to users.

### Modified Capabilities

- `categories`: an entry holds a last name and an optional first name.
- `competition-rules`: the rules the organizer enters are checked.
- `loading`: the bar and plates the organizer enters are checked.

## Open Questions

- How does the file lock behave on Windows, macOS and Linux? To study before task
  2.5; the spec only sets the behavior.

## Impact

- New `apps/desktop` (Tauri 2, Svelte 5), and new `crates/osm_session` for the
  competition file, both depending on `crates/osm_domain`.
- Reuses OpenStreetlifting translations (`frontend/src/lib/i18n/*.ts`) and
  design system; a shared `packages/ui` may follow.
- Depends on the OpenStreetlifting athlete search API, which is read-only, and
  on its import format (`competition.toml` and `entries.csv`).
- `osm_domain`: first and last name, and the details of the meet. The merge also
  needs the replay order of events fixed, in a pull request of its own.
- Depends on `add-withdrawals` for skips, withdrawals and disqualifications.
