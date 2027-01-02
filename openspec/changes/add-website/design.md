# Design

## Context

See proposal.md for the motivation. The constraints that shape the approach:

- release-please publishes the GitHub release when its PR merges, before any
  installer is built. A release is therefore public and "latest" while it is
  still empty. v0.1.0 is in this state for good.
- release-please tracks the whole repository as one package, so a
  `feat(website)` commit would bump the app and enter its changelog.
- `brand/` already holds the logo, favicons and social image.
- `add-docs-site` adds a second static site and reuses the choices made here.

## Goals / Non-Goals

**Goals:**

- Plain static files, with no server to run or keep up.
- One source for versions, installers and notes: the GitHub releases.

**Non-Goals:**

- Sharing UI components with the app or OpenStreetlifting. Three pages do not
  justify a shared package.

## Decisions

**Astro.** It renders to HTML with no JavaScript by default, which suits three
mostly static pages, and its documentation theme Starlight covers
`add-docs-site`, so both sites share one toolchain. Alternative: SvelteKit with
the static adapter, as the app and OpenStreetlifting use Svelte 5. It would
allow reusing their components, and becomes the better choice if the site needs
live rankings or accounts; the docs would then need a second toolchain.

**Own package in `apps/website`.** It has its own `package.json` and pnpm
lockfile, like OpenStreetlifting's `frontend`. A pnpm workspace can come when
two packages share code.

**Read releases at build time.** The build calls the GitHub releases API, keeps
the stable releases and writes the result into the HTML. Alternative: call
GitHub from the visitor's browser. It would always be current, but it breaks
the no-tracking requirement, depends on GitHub's rate limits for each visitor,
and needs an error state on the most important button of the site. The cost of
building ahead is that each release must trigger a deploy.

**Offer complete releases only.** GitHub's `releases/latest` ignores drafts and
pre-releases but not empty releases, so the site lists all releases and chooses
for itself. A pure function takes the releases and returns the offered version;
it holds every rule of `app-download` and is tested with JSON fixtures. A file
counts as an installer by its extension: `.exe` and `.msi` for Windows, `.dmg`
for macOS, `.AppImage`, `.deb` and `.rpm` for Linux. The processor comes from
the file name. Checksums come from the `digest` field GitHub adds to assets.

**Deploy after the upload.** The jobs run in order in `release-please.yaml`:
create the release, build and attach the installers, deploy the site. Listening
to GitHub's `release: published` event would deploy before the installers exist.
The deploy is a reusable workflow, also run on pushes to `main` that touch the
site, and by hand after editing release notes.

**Release notes come from the GitHub release body.** release-please fills it
from commit titles, which speak to developers ("1.1a add exact mass type").
Maintainers can rewrite the body on GitHub in plain words, then run the deploy.
Alternative: a hand-written file per version, translated in five languages;
better for readers, but a chore that would block each release. Raw HTML is
dropped when the Markdown is rendered, because titles come from contributors.

**Languages.** English at `/`, the others at `/fr/`, `/de/`, `/it/` and `/pl/`,
with `hreflang` links. There is no redirect from the browser's language: it
would need code at the edge, and it surprises people who open a shared link.
Strings live in one typed dictionary per language, so a missing key fails the
type check that runs before the build.

**Ko-fi for donations.** Donors need no GitHub account and can give once. The site
only links to it, so no payment script or cookie loads. Alternative: GitHub
Sponsors; rejected, few athletes and organizers have an account.

**Cloudflare Workers static assets.** Cloudflare recommends Workers over Pages
for new projects. GitHub Actions deploys with Wrangler, so the release workflow
controls the order. Workers needs the domain's nameservers to be on Cloudflare.
Pull requests from this repository get a preview address; those from forks only
get the build and tests, since they have no access to the secrets.

**Keep the site out of app releases.** Add `apps/website` to `exclude-paths` in
`release-please-config.json`. A commit that touches both the site and the app
should still count for the app; task 1.2 checks it.

**Tests.** Vitest covers the release rules. Playwright covers the built site,
from fixtures: languages, system order, JavaScript off, 320 px width, requests
and cookies.

## Risks / Trade-offs

- [One system's build fails, so nobody gets the new version] → The previous
  version stays on offer and the failed job is visible. Offering a partial
  release would leave two computers of one meet on different versions.
- [Installers are not signed, so Windows and macOS warn or block] → Signing
  needs paid certificates and belongs to the desktop app. The installation page
  of `add-docs-site` explains the warnings.
- [The first notes on the changelog are unreadable to organizers] → Rewrite the
  v0.1.0 body before launch (task 3.2).
- [A bad deploy reaches visitors] → Roll back to the previous version with
  Wrangler.

## Migration Plan

1. Put the openstreetmeet.org zone on Cloudflare and add the deploy secrets.
2. Deploy to the preview address and check it.
3. Attach the domain. To undo, detach it; nothing else depends on it.

## Open Questions

- The address of the Ko-fi page. The button stays hidden until it is set.
- The text of the legal notice: what the law asks of the publisher, to check before
  the domain goes live.
