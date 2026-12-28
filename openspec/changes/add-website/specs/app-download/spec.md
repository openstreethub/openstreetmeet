# Spec Delta

## Purpose

Gives organizers the right installer for their computer, from a release that is
ready on every supported system.

## ADDED Requirements

### Requirement: Offered version

The site SHALL offer the highest version among the published releases that have
an installer for Windows, macOS and Linux. Drafts and pre-releases SHALL NOT be
offered. The home page SHALL show the offered version and its release date.

#### Scenario: New release

- **WHEN** 0.3.0 is published with installers for the three systems
- **THEN** the home page offers 0.3.0 with its release date

#### Scenario: Incomplete release

- **WHEN** 0.3.0 has no macOS installer and 0.2.0 has all three
- **THEN** the home page offers 0.2.0

#### Scenario: Pre-release

- **WHEN** 0.4.0-beta.1 is a pre-release and 0.3.0 is complete
- **THEN** the home page offers 0.3.0

### Requirement: Nothing to download yet

When no release can be offered, the home page SHALL say the app is not
available yet and link to the source code, with no download button.

#### Scenario: Releases without installers

- **WHEN** the only release is 0.1.0, which has no installer
- **THEN** the home page says the app is not available yet

### Requirement: Installers for each system

The home page SHALL list every installer of the offered version, grouped by
system, with its file type, processor type, size and SHA-256 checksum. Other
files attached to the release SHALL NOT be listed.

#### Scenario: Two Mac processors

- **WHEN** the offered version has an Apple silicon and an Intel installer
- **THEN** both are listed under macOS, each with its processor named

#### Scenario: Signature file

- **WHEN** the release also holds a `.sig` file
- **THEN** the home page does not list it

### Requirement: Suggested system

The home page SHALL put the visitor's system first when the browser reports it,
and SHALL keep every other installer reachable.

#### Scenario: Visit from Windows

- **WHEN** a visitor opens the home page on Windows
- **THEN** the Windows installers come first, and the macOS and Linux ones are
  still listed

#### Scenario: Unknown system or no JavaScript

- **WHEN** the browser does not report a supported system, or JavaScript is off
- **THEN** the installers of the three systems are listed and can be downloaded

### Requirement: Site follows the releases

Once a release has its installers, the site SHALL offer it without any manual
edit. If the releases cannot be read, the site already online SHALL stay
unchanged.

#### Scenario: GitHub is unreachable

- **WHEN** the site is rebuilt while the releases cannot be read
- **THEN** the update fails visibly and visitors still see the previous site
