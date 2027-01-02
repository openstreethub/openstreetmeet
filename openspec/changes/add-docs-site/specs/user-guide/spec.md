# Spec Delta

## Purpose

Teaches volunteers to set up and run a meet with the app, before the day and in
a venue without internet.

## ADDED Requirements

### Requirement: Guide in the order of a meet

The guide SHALL cover installation, meet setup, registration, weigh-in, the
scoring table, corrections and appeals, two platforms, backups and results, in
that order. Each chapter SHALL link to the next one.

#### Scenario: Follow the guide

- **WHEN** a reader finishes the registration chapter
- **THEN** the page links to the weigh-in chapter

### Requirement: Quick start

The guide SHALL have a quick start that takes a new user from the installed app
to exported results with a small practice meet, using only the steps on the
page.

#### Scenario: First practice meet

- **WHEN** someone who has never used the app follows the quick start
- **THEN** they export the results of the practice meet without opening another
  page

### Requirement: Installation help

The installation chapter SHALL give the steps for Windows, macOS and Linux,
including what to do when the system warns about the installer, and how to check
the file's checksum.

#### Scenario: Warning on Windows

- **WHEN** Windows warns that it does not know the app's publisher
- **THEN** the chapter shows that warning and the steps to check the file and
  continue

### Requirement: Recovery help

The guide SHALL explain how to continue a meet after a crash, a power cut or the
loss of the computer. The page SHALL be linked from the guide's home page.

#### Scenario: Computer lost during the meet

- **WHEN** the computer stops working and a copy of the competition file exists
- **THEN** the page gives the steps to continue the meet on another computer

### Requirement: Publication help

The results chapter SHALL explain what the export makes public, what the organizer
must tell the athletes before the meet, and how to mark an athlete who refuses.

#### Scenario: Athlete refuses publication

- **WHEN** an athlete refuses to have their name published
- **THEN** the chapter gives the steps to mark them and says what stays public

### Requirement: Guide languages

The guide SHALL be available in English and French. A page with no French
version SHALL show in English with a notice in French.

#### Scenario: Page not translated

- **WHEN** a reader opens a page in French that only exists in English
- **THEN** the English page shows, with a notice in French that it is not
  translated yet

### Requirement: Search

The guide SHALL have a search over its pages in the reader's language, with no
request to another domain.

#### Scenario: Search for appeals

- **WHEN** a reader searches for "appeal"
- **THEN** the corrections and appeals chapter is in the results

### Requirement: Printable guide

The guide SHALL have, in each language, one page that holds every chapter and
can be printed or saved for use without internet.

#### Scenario: Take the guide to the venue

- **WHEN** an organizer prints the page to a PDF and opens it offline
- **THEN** every chapter is there with its pictures, and without menus

### Requirement: No broken links

A link inside the guide SHALL always lead to an existing page or section.

#### Scenario: Renamed page

- **WHEN** a page is renamed and another page still links to its old address
- **THEN** the guide's build fails and names the link
