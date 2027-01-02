# Spec Delta

## ADDED Requirements

### Requirement: Rules are checked when entered

The system SHALL refuse a negative minimum opener or tolerance, a minimum jump,
record jump or weight class limit of zero or less, a meet without a division, two
divisions whose names differ only by case, and an age range whose maximum is not
above its minimum. It SHALL name what is wrong.

#### Scenario: Bodyweight muscle-up

- **WHEN** the organizer sets the minimum opener of the muscle-up to 0 kg
- **THEN** the rules are accepted

#### Scenario: Division entered twice

- **WHEN** the organizer adds the divisions "Open" and "open"
- **THEN** the rules are refused because two divisions have the same name
