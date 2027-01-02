# Spec Delta

## ADDED Requirements

### Requirement: Rules are checked when entered

The system SHALL refuse rules with a negative minimum opener, a minimum jump or a
record jump of zero or less for a contested lift, a negative tolerance, a weight
class limit of zero or less, no division, or two divisions whose names differ only
by case. It SHALL refuse an age range whose maximum is not above its minimum, and
name what is wrong.

#### Scenario: Bodyweight muscle-up

- **WHEN** the organizer sets the minimum opener of the muscle-up to 0 kg
- **THEN** the rules are accepted

#### Scenario: Division entered twice

- **WHEN** the organizer adds the divisions "Open" and "open"
- **THEN** the rules are refused because two divisions have the same name
