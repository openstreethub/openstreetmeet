# Proposal

## Why

OpenStreetMeet has no public page: an organizer who hears about it lands on a
GitHub repository and has to find the right installer in a release list. A
small site at openstreetmeet.org tells them what the app does and gives them
the installer for their computer.

## What Changes

- New static site `apps/website`, served at openstreetmeet.org, with three pages:
  - Home: a short presentation, the current version, the downloads for Windows,
    macOS and Linux, and a donate button that opens Ko-fi.
  - Changelog: every stable release with its date and notes.
  - Legal notice: who publishes and hosts the site.
- Available in English, French, German, Italian and Polish. Release notes stay
  in English.
- Versions, installers and notes come from the GitHub releases. Publishing a
  release updates the site with no manual edit.
- Until a release has installers for the three systems, the home page says the
  app is not available yet. This is the case today: v0.1.0 has none.
- The release workflow attaches the installers to the GitHub release.
- The work starts after the first version of the desktop app, except for the
  installers, which that version needs.
- Site commits no longer bump the app version or appear in its changelog.

Out of scope: automatic updates inside the app, code signing, a blog, accounts,
analytics, downloads of older versions (the changelog links to GitHub), and the
user guide (`add-docs-site`).

## Capabilities

### New Capabilities

- `website`: the presentation, donate button, legal notice, languages and privacy
  of openstreetmeet.org.
- `app-download`: which version is offered, and the installers for each system.
- `changelog`: the public list of releases and their notes.

### Modified Capabilities

None.

## Impact

- New `apps/website` and its CI and deploy workflows.
- `release-please.yaml` attaches installers and then deploys the site;
  `release-please-config.json` ignores the site's folder; `renovate.json` covers
  npm packages.
- The installers depend on task 1.2 of `add-desktop-poc`, which builds the
  bundles. The rest of the site does not wait for it.
- New services: a Cloudflare account that manages the openstreetmeet.org zone,
  and a Ko-fi page. The domain did not resolve on 2026-12-26.
