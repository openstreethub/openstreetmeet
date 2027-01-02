# Spec Delta

## ADDED Requirements

### Requirement: Entries are checked when entered

The system SHALL refuse an athlete whose name is blank or longer than 100
characters, whose date of birth is not before the first day of the meet, or whose
bodyweight is below 20 kg or above 300 kg. An athlete who is not weighed yet SHALL
be accepted.

#### Scenario: Misplaced decimal point

- **WHEN** an official enters a bodyweight of 724 kg for 72.4 kg
- **THEN** the bodyweight is refused

#### Scenario: Before the weigh-in

- **WHEN** the organizer adds an athlete without a bodyweight
- **THEN** the athlete is accepted

## MODIFIED Requirements

### Requirement: Entry

An entry SHALL hold the athlete's last name, optional first name, sex, date of
birth, division, weight class and guest flag, and once known their bodyweight and
the day, platform and flight they lift in. Names SHALL be compared by last name,
then by first name.

#### Scenario: Entry placed in a flight

- **WHEN** an entry is assigned day 1, platform 2 and flight B
- **THEN** it appears in the lifting order of day 1, platform 2, flight B

#### Scenario: Same last name

- **WHEN** only the name separates "Marie Alves" and "Bruno Alves" in the lifting
  order
- **THEN** Bruno lifts before Marie
