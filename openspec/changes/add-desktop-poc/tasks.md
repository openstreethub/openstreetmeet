# Tasks

## 1. App skeleton

- [x] 1.1 Create `apps/desktop` with Tauri 2 and Svelte 5 depending on
      `crates/osm_domain`, with Vitest and Testing Library set up; verify
      `cargo tauri dev` opens a window on Linux and a sample component test
      passes
- [x] 1.2 Set up CI builds for Windows, macOS and Linux in a workflow of their
      own, with the version read from `Cargo.toml`, and document how to build the
      app; verify the installers of the three systems are produced with the version
      of the workspace
- [x] 1.3 Port the OpenStreetlifting i18n module and design system tokens;
      verify a test page renders in all five languages

## 2. Competition file

- [x] 2.1 Create `crates/osm_session` and implement new/open/save with meet id,
      platform number, schema and app versions, atomic writes and
      save-before-confirm; verify a test that kills the process mid-write leaves a
      readable file, and the second-platform, newer-file and unknown-field
      scenarios
- [x] 2.2 Implement backups in the write path (5 minutes since the newest one)
      with pruning and "open backup"; verify tests for the 5-minute interval,
      no backup when nothing is saved, and the 50-file limit
- [ ] 2.3 Implement the migration runner, and keep an example file of each schema
      version in the tests; verify the old-file scenario. Postponed until schema
      version 2: version 1 can change until the first public release
- [x] 2.4 Implement merge of another platform's file, with the list of entries that
      differ; verify the weigh-in-on-the-other-computer, two-platform,
      same-platform-number, athlete-recorded-in-both-files, different-meet,
      bodyweight-corrected-in-one-file, bodyweight-recorded-in-one-file and
      athlete-moved-to-another-platform scenarios
- [x] 2.5 Lock the open file, after studying the lock on the three systems;
      verify the file-already-open, open-still-refused-after-a-save,
      file-opened-through-a-link, backup-restored-while-the-meet-is-open and
      reopen-after-a-crash scenarios on Windows, macOS and Linux
- [ ] 2.6 Copy backups to a second folder; verify the computer-lost,
      USB-stick-unplugged, unplugged-before-closing, shared-USB-stick and
      same-disk scenarios

## 3. Setup and registration

- [ ] 3.1 Build the meet setup page (meet details, preset picker, contested lifts, rules
      editor including tolerances, appeals per athlete and no lift reasons,
      classes, divisions with age ranges, plates, unit, platform number); verify
      applying each preset fills the form, and the local-meet and
      preset-and-custom-reasons scenarios
- [ ] 3.2 Split the entry name into first and last name in `osm_domain`, then
      build manual registration with duplicate warning and refusal of publication;
      verify the same-last-name, add, too-old-for-the-division, duplicate and
      athlete-objects-at-weigh-in scenarios
- [ ] 3.3 Document the CSV template, then build CSV import with per-row errors;
      verify the unknown-class scenario
- [ ] 3.4 Build the OpenStreetlifting search and link flow with offline
      message; verify both scenarios with a mocked server

## 4. Weigh-in

- [ ] 4.1 Build the weigh-in page (bodyweight, openers, setup heights,
      out-of-class flag); verify the over-the-limit and
      one-weigh-in-desk-for-two-platforms scenarios
- [ ] 4.2 Build manual flights; verify the move scenario

## 5. Scoring table

- [ ] 5.1 Build the scoring table (current lifter, plates, next lifters,
      keyboard declare and judge, no lift reasons), for the session's platform
      only; verify the after-judgment, keyboard, typed-reason,
      athlete-of-another-platform and computer-of-platform-2-breaks scenarios
- [ ] 5.2 Show refusals with the translated rule and the head-judge override
      with name and reason; verify the refused-jump scenario
- [ ] 5.3 Add corrections, retakes, appeals with appeals left, jury overrides,
      the review mark, record flag and event history; verify the
      fix-a-judgment, appeal-with-none-left, review-after-a-won-appeal and
      micro-jump scenarios
- [ ] 5.4 Benchmark with a generated 500-athlete meet; verify every action
      recomputes and renders within 100 ms, and report the file write time
      apart
- [ ] 5.5 Show the next flight; verify the flight-B-warming-up and
      no-next-flight scenarios
- [ ] 5.6 Add skips, withdrawals and disqualifications, once `add-withdrawals` is
      implemented; verify the attempt-skipped, wrong-athlete-withdrawn and
      disqualification-without-a-name scenarios

## 6. Results

- [ ] 6.1 Build the results page, the consent and the zip for OpenStreetlifting;
      verify the no-consent, failed-bodyweight-attempt, missing-country, no-show,
      injured-before-the-squat, guest-with-the-best-total, athlete-never-weighed and
      second-place-refuses-publication scenarios, and that an exported meet imports
      into a local OpenStreetlifting instance
- [ ] 6.2 Add the kg/lb display toggle; verify the pounds scenario
- [ ] 6.3 Open the email draft and show the zip; verify the send-after-the-meet
      and no-mail-program scenarios

## 7. User guide and dry run

- [ ] 7.1 Write the user guide, which asks for the same version of the app on every
      computer; verify that a volunteer can prepare a two-platform meet with it
- [ ] 7.2 Run the reference mock competition end to end on Windows with the
      network off; verify results match the `osm_domain` reference fixture

## Workflow follow-up

- Archive after `add-core-domain` is archived.
