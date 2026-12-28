# Design

## Context

See proposal.md for the motivation. `add-website` sets the toolchain (Astro),
the hosting (Cloudflare Workers static assets) and the deploy workflow. The app
screens the guide describes are not built yet.

## Goals / Non-Goals

**Goals:**

- A contributor can fix a page by editing one Markdown file.
- The guide changes in the same pull request as the screen it describes.

**Non-Goals:**

- Generating the guide from the code or the specs.

## Decisions

**Starlight.** Astro's documentation theme brings navigation, search and
languages, and shows the default language with a notice when a translation is
missing, which is the behavior the spec asks for. Its search index is built
with the site and served from it. Alternative: mdBook, which
docs.openstreetlifting.org uses. It is simpler and already known, and would be
the choice for an English-only guide, but it builds one language per book and
has no fallback for missing pages.

**English at `/`, French at `/fr/`,** the same scheme as the website.

**Own package in `apps/docs`,** deployed as a second Worker, and added to the
release-please `exclude-paths` next to `apps/website`.

**One version of the guide, deployed from `main`.** Organizers should run the
latest version, and a guide per version multiplies the translation work. A page
that describes something not released yet names the version that brings it.
Revisit if organizers stay on old versions after 1.0.

**Printable guide as a page.** `/print/` renders all chapters in order with a
print stylesheet, and the browser makes the PDF. Alternative: generate PDFs in
CI, which adds a headless browser to each deploy for the same result. Links
between chapters must become links inside the page.

**Screenshots by hand, in English.** They live next to the page that uses them.
Taking them automatically needs an app driver, which `add-desktop-poc` leaves
out. Text names each button, so a page still works when a picture is old.

**Tests.** The build checks links. Playwright covers language fallback, search
and the printable page. The quick start is tested by a person who has never
used the app.

## Risks / Trade-offs

- [The guide falls behind the app] → A change to a screen updates its chapter in
  the same pull request. The quick start is replayed before the launch.
- [The French pages fall behind the English ones] → The fallback covers missing
  pages, not old ones. Update both in one pull request, or delete the French
  page so the English one shows.
- [Chapters wait for the app, so the change stays open for long] → The site goes
  online with its first chapter; the others follow one by one.

## Migration Plan

Deploy to the preview address, then attach docs.openstreetmeet.org once the
installation chapter exists. The website links to the guide from then on.
