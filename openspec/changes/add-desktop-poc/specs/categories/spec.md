# Spec Delta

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
