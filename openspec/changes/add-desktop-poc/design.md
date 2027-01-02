# Design

## Context

Builds on `crates/osm_domain` from `add-core-domain`, which must land first.
OpenStreetlifting (`../openstreetlifting/frontend`) provides the Svelte 5 design
system and TypeScript translation files (`src/lib/i18n/{en,fr,de,it,pl}.ts`).
OpenLifter is the reference for navigation and page flow (meet setup,
registration, weigh-ins, flight order, lifting, results: `src/components/`),
not for rules. It persists to browser localStorage (`src/store.ts:29`); this
app writes to disk itself.

## Goals / Non-Goals

**Goals:**

- One process: Tauri window, Rust commands, core in memory.
- The UI never computes rules; it renders what the core returns.

**Non-Goals:**

- LAN server and secondary screens (phase 2). The command layer is shaped so the
  same state can be pushed over a websocket later.

## Decisions

**Tauri 2 over a browser app.** Native atomic writes to a user-chosen path, no
localStorage limits, and a process that can host the phase 2 server.
Alternative: OpenLifter-style static web app; rejected because the browser
cannot guarantee the write before confirming an action.

**Crates.** `crates/osm_session` holds the open meet: it records an event, writes
the file and returns the new state. It also covers backups, migrations, the merge
and the file lock. It depends on `osm_domain`, which stays free of files, and
knows nothing of Tauri, so the phase 2 server can use it and its tests need no
window. The desktop crate only holds the Tauri commands, which call
`osm_session`. Alternative: keep this code in the desktop crate; rejected, the
server would then depend on the desktop app.

**Command flow.** The UI sends one command per user action (`declare`, `judge`,
`correct`, ...). The command calls `osm_session`, which appends the event, writes
the file, then returns the recomputed view state. The UI shows success only after
the write returns, which gives the "save on every event" requirement.

**One platform per scoring table.** The Rust commands of the scoring table
compare the platform of the athlete's flight with the one of the session, so the
UI cannot bypass the check. Setup and weigh-in have no such check: one desk
often weighs in every platform. Alternative: weigh in each platform on its own
computer; rejected, it forces one desk per platform.

**Atomic write.** Write `<file>.tmp`, `fsync`, rename over the file, `fsync` the
directory. `rename` replaces atomically on POSIX and, through Rust's
`std::fs::rename`, on Windows (unverified for network drives; document that the
file must be on a local disk).

**File lock.** An exclusive OS lock on a separate `<file>.lock`, held while the
meet is open. The lock cannot be on the competition file: each save renames a new
file over it, so the lock would stay on the replaced file. The OS drops the lock
when the process ends, so a crash leaves at most an unlocked file. Alternative: a
lock file whose mere presence means "open"; rejected, a crash would block the
meet. `std::fs::File::try_lock` provides it on the three systems. The empty lock
file stays after the meet is closed, since deleting it while another app opens it
would let two apps hold a lock. A symbolic link is followed to its file first:
both paths then share one lock, and a save replaces the file, not the link. A
file on a disk without locks, such as some network drives, does not open. The
lock does not cover a copy opened on another computer; the merge refuses the
conflicting events.

**Second backup folder.** Copied in a thread, outside the write path, one copy at a
time, always of the newest backup, so a slow USB stick never delays a judgment. If a
copy is still running when the next one is due, the app skips the new one and warns,
since the disk may no longer respond. Only closing the meet waits for its copy. The
app remembers the folder in its own settings: the competition file moves between
computers, and the path only makes sense on one of them. Each platform of a meet has
its own subfolder, named after the file, the platform and the meet id, so two
computers can share a USB stick without deleting each other's copies. The app never
creates the chosen folder: when the USB stick is unplugged, its path could otherwise
be created on the computer's own disk, and the copy would seem to succeed.

**Backups.** In the write path, copy to `<name>.backups/<timestamp>.json` when
the newest backup is 5 minutes old or more; prune to 50. No timer: when nothing
is saved, nothing changes and nothing is copied. Every save is already in the
competition file, so about 5 minutes of changes is the most to enter again if
that file is lost. Each backup is a full copy, which opens on its own: about
1 MB for 150 athletes, 4 MB for 500. Alternative: store only what changed since
the last backup; rejected, one damaged file would lose the ones that follow.

**File format.**
`{ "schema_version": N, "app_version", "meet_id", "platform", "meet" }`, where
`meet` is the `Meet` of `osm_domain`: its details, rules, inventory, entries and
events. No database: a meet is a few thousand events, about
a megabyte, so rewriting the whole file per event is cheap, and one JSON file
can be copied to a USB stick, read by hand and merged. Migrations are pure
functions `vN -> vN+1` on `serde_json::Value`, in `osm_session`.

**File version.** `schema_version` is a single number that goes up with every
change to the format, including a new field or a new kind of event. It alone
decides whether the app can open a file. `app_version`, the version of the app that
last wrote the file, only serves the message that refuses a newer file. Reading
refuses unknown fields, so a format change that forgot its new number cannot lose
data. Alternative: semantic versioning, where an older app opens a newer minor
version; rejected, an older app that ignores a new rule or event shows wrong results
and erases it on the next save.

**App releases.** A release that only fixes bugs never changes `schema_version`,
so computers on 0.5.1 and 0.5.2 can share files. A change to the computed
results of an existing meet counts as breaking, even when the format stays the
same; the reference meet of `osm_domain` detects it. Version 1 can still change
until the first public release. From then on, an example file of each version
stays in the tests.

**Merge.** Refuse a file with another `meet_id` or the same platform number.
Union the logs by `EventId`; an id present on both sides with different content
means that two sessions shared a platform number, or that one recorded events
after restoring a backup, so refuse the whole merge, name the platform, and leave
both files unchanged. Rule changes are refused like athletes: only one file may
hold new ones.
An athlete with events that only the first file holds and others that only the
second holds was recorded in both files at once, so refuse and name them.
Alternative: let the user pick a platform per athlete; rejected for now, it needs a
screen and an event to record the choice.

**Entries that differ.** Bodyweight and flight are not in the log, so nothing says
which value is newer. An athlete lifts on one platform, whose session is the one
that needs the right data, so its version wins, after the user has seen the list.
A bodyweight recorded in only one file is always kept, since the other file has no
value to compare it with. To remove a bodyweight, remove it in both files.
Alternative: record each change of an entry as an event; more exact, and the better
choice if the list proves long in practice, but it adds an event for every field.

**Replay order.** A new event takes a `seq` one above the highest `seq` in the
file, from any platform, and events replay by `seq`, then platform. An event then
always follows those its session had already seen, without trusting clocks (a
Lamport clock). Events recorded apart keep an arbitrary but fixed order, which the
refusal above makes harmless for attempts. Alternative: sort by timestamp;
rejected, computer clocks drift.

**Translations.** Copy OpenStreetlifting's i18n module approach: typed TS
dictionaries whose keys are the English texts. Core `RuleViolation` variants map
to those texts. Sharing through a `packages/ui` workspace package comes when both
projects need it.

**OpenStreetlifting search.** HTTP from the Rust side, short timeout, result
cached per session. Offline is detected by request failure, not by OS network
state. `GET /api/v1/athletes/search` returns the slug, names, gender and country,
with no date of birth.

**Results by email.** OpenStreetlifting takes data only as source files in its
repository, so its maintainer opens the pull request. A `mailto:` link cannot
carry an attachment, so the app opens the draft and shows the zip in its folder.
Alternative: a guided GitHub pull request; rejected, most volunteers do not use
Git.

**Athletes OpenStreetlifting cannot import.** Its importer refuses a total without a
place, so guests get their own division, as it already accepts any division name.
Marking them disqualified would be false and would void their lifts there. No change
to OpenStreetlifting is needed.

**Refused publication.** Removing the row would leave a gap in the places, which the
importer refuses. The name becomes a label holding a part of the meet id, since
OpenStreetlifting would join two athletes with the same label. This hides the name
but is not full anonymity, and the app says so.

**Tests.** Many unit tests; integration tests on `osm_session` in Rust (save
before confirm, merge, migration) and on Svelte components with Vitest and
Testing Library (keyboard judgment, refusal shown, French display). A session or
component test counts as the integration test a spec scenario needs.
No end-to-end driver in v1; task 7.2 checks the whole app by hand.

## Risks / Trade-offs

- [Two computers run different versions of the app, with no internet at the
  venue] → The newer app opens and merges the older file, never the reverse. The
  user guide asks organizers to install the same version on every computer
  before the meet.
- [The OpenStreetlifting import format changes] → Task 6.1 checks an export with
  the OpenStreetlifting importer.
- [Users put the file on a synced folder (Dropbox, OneDrive) that rewrites it] →
  Warn when the path is inside a known sync folder.
- [Events recorded after restoring a backup reuse the ids of the lost ones] →
  The merge refuses them. Merging the other platform's file first brings the lost
  events back.
- [100 ms budget with full recompute] → The budget covers recompute and render,
  not the file write, whose `fsync` can take longer on a USB stick. Benchmark
  with a generated 500-athlete meet in task 5.4 and report the write time
  apart; cache per flight only if the recompute fails the budget.

## Migration Plan

New app; schema version starts at 1.
