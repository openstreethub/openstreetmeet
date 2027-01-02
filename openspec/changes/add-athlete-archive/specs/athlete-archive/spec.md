# Spec Delta

## Purpose

Makes the athletes of OpenStreetlifting searchable at a venue without internet.

## ADDED Requirements

### Requirement: Downloaded archive

When online, the app SHALL download the archive in the background and replace the
previous one completely. It SHALL keep only the names, sex, country and slug of the
athletes, and SHALL delete the rest once read. It SHALL show the date of the archive.
A failed or damaged download SHALL keep the previous archive.

#### Scenario: Connection lost during the download

- **WHEN** the connection drops halfway
- **THEN** the previous archive still works and its date does not change

#### Scenario: Results not kept

- **WHEN** a download is finished
- **THEN** the computer holds no attempt and no bodyweight from the archive

#### Scenario: Athlete removed from OpenStreetlifting

- **WHEN** an athlete's name was removed and the app downloads the new archive
- **THEN** the search no longer finds that name

### Requirement: Search without internet

The athlete search SHALL use the archive when there is no network, ignoring case
and accents, and SHALL show the date of the archive. Without an archive, the
search SHALL say that it needs a connection.

#### Scenario: Registration at the venue

- **WHEN** the computer is offline with an archive and the user searches
  "clement"
- **THEN** athletes named "Clément" are found and can be linked

### Requirement: Old archive

The app SHALL warn when the archive is older than 30 days and ask the user to go
online, since it may hold athletes who were removed since. The search SHALL keep
working.

#### Scenario: Archive of last season

- **WHEN** the computer is offline with an archive 45 days old
- **THEN** the search works and shows a warning with the date of the archive

### Requirement: Archive kept apart from the meet

The archive SHALL not be stored in the competition file. An entry SHALL keep only
the data of its own linked athlete.

#### Scenario: Meet file opened elsewhere

- **WHEN** the competition file is opened on a computer without the archive
- **THEN** the meet opens with its linked athletes
