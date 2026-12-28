# Tasks

## 1. Home page online

- [ ] 1.1 Create `apps/website` with Astro, Vitest and Playwright, and an
      English home page using the logo and icons of `brand/`; verify the
      first-visit-on-a-phone and open-the-home-page scenarios
- [ ] 1.2 Add `ci-website.yaml` (format, types, tests, build), exclude
      `apps/website` in `release-please-config.json` and cover npm in
      `renovate.json`; verify CI runs on a site change only, and a release-please
      dry run ignores a `feat(website)` commit
- [ ] 1.3 Add the Wrangler config and the reusable deploy workflow, with
      previews for pull requests; verify a pull request gets a working preview
      address
- [ ] 1.4 Add the four other languages and the language picker; verify the
      missing-translation scenario, and that each language opens at its address

## 2. Downloads

- [ ] 2.1 Read the releases at build time and choose the offered version;
      verify the new-release, incomplete-release, pre-release,
      releases-without-installers and GitHub-is-unreachable scenarios
- [ ] 2.2 List the installers with processor, size and checksum; verify the
      two-Mac-processors and signature-file scenarios
- [ ] 2.3 Put the visitor's system first; verify the visit-from-Windows and
      unknown-system-or-no-JavaScript scenarios

## 3. Changelog

- [ ] 3.1 Build the changelog page in the five languages; verify the
      two-releases, release-without-installers, share-a-version,
      script-in-the-notes and switch-language scenarios
- [ ] 3.2 Rewrite the v0.1.0 release notes on GitHub in plain words; verify they
      read well on the preview

## 4. Launch

- [ ] 4.1 Add the donate button with its Ko-fi address in the site config; verify the
      donate and no-donation-page-set scenarios
- [ ] 4.2 Add the legal notice in the five languages, with the text settled by the
      publisher; verify the find-the-publisher and notice-not-filled-in scenarios
- [ ] 4.3 Attach openstreetmeet.org; verify the site opens over HTTPS, and set the
      address on the GitHub repository

## 5. Installers in releases

- [ ] 5.1 Build the installers in the release workflow and attach them to the release;
      verify a release holds an installer for each system. Needs task 1.2 of
      `add-desktop-poc`, and ships with the first version of the app, before the rest
      of this change
- [ ] 5.2 Deploy the site once the installers are attached; verify a release offers
      its installers on openstreetmeet.org with no manual step
- [ ] 5.3 Install the app from the site on Windows, macOS and Linux; verify it
      opens, and that the checksums match the downloaded files
