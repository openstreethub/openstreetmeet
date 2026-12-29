# Spec Delta

## Purpose

Presents OpenStreetmeet to meet organizers at openstreetmeet.org, in their
language, and lets them support the project.

## ADDED Requirements

### Requirement: Presentation

The home page SHALL say what the app does, that it runs a meet without
internet, and that it is free and open source. It SHALL link to the changelog,
the source code and OpenStreetlifting.

#### Scenario: First visit on a phone

- **WHEN** a visitor opens the home page on a 320 px wide screen
- **THEN** the presentation and the links are readable without scrolling
  sideways

### Requirement: Donate button

The home page SHALL show a donate button that opens the project's donation
page. The site SHALL NOT collect any payment detail itself.

#### Scenario: Donate

- **WHEN** a visitor presses the donate button
- **THEN** the project's donation page opens on the donation service's own site

#### Scenario: No donation page set

- **WHEN** the site is built without a donation address
- **THEN** no donate button is shown

### Requirement: Legal notice

Every page SHALL link to a legal notice that names the publisher of the site, its
host and a contact address. The site SHALL not be built for openstreetmeet.org while
one of them is missing.

#### Scenario: Find the publisher

- **WHEN** a visitor opens the legal notice from the changelog
- **THEN** it names the publisher, the host and a contact address, in the visitor's
  language

#### Scenario: Notice not filled in

- **WHEN** the site is built for openstreetmeet.org without the publisher's name
- **THEN** the build fails and names what is missing

### Requirement: Website languages

Every page SHALL exist in English, French, German, Italian and Polish, each at
its own address. English SHALL be served at the root. Release notes SHALL stay
in the language they were written in.

#### Scenario: Switch language

- **WHEN** a visitor on the English changelog picks French
- **THEN** the French changelog opens, with its release notes still in English

#### Scenario: Missing translation

- **WHEN** a text has no translation in one of the five languages
- **THEN** the site build fails and names the text and the language

### Requirement: No tracking

The site SHALL set no cookie and SHALL load nothing from another domain.

#### Scenario: Open the home page

- **WHEN** a visitor opens the home page
- **THEN** every request goes to openstreetmeet.org and no cookie is stored
