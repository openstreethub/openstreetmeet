# Spec Delta

## Purpose

Shows organizers what changed in each version, so they can decide whether to
update before a meet.

## ADDED Requirements

### Requirement: Release list

The changelog SHALL list every published release except drafts and pre-releases,
highest version first, each with its version, date, notes and a link to the
release on GitHub.

#### Scenario: Two releases

- **WHEN** 0.2.0 and 0.10.0 are published
- **THEN** 0.10.0 comes first

#### Scenario: Release without installers

- **WHEN** 0.1.0 was published without an installer for each system
- **THEN** it is listed and marked as not available for download

### Requirement: Link to one version

Each release in the changelog SHALL have its own address.

#### Scenario: Share a version

- **WHEN** a visitor opens the address of 0.2.0 in the changelog
- **THEN** the page opens at the notes of 0.2.0

### Requirement: Safe release notes

Release notes SHALL be shown with their headings, lists and links. HTML written
in the notes SHALL NOT run or change the page.

#### Scenario: Script in the notes

- **WHEN** the notes of a release contain a `<script>` tag
- **THEN** the script does not run and the other notes are shown
