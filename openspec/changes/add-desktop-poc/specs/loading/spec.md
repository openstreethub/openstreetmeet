# Spec Delta

## ADDED Requirements

### Requirement: Inventory is checked when entered

The system SHALL refuse a bar or a plate that weighs zero or less, and collars with
a negative weight.

#### Scenario: Plate without a weight

- **WHEN** the organizer adds a plate of 0 kg
- **THEN** the inventory is refused because a plate must weigh more than zero

#### Scenario: Bar without collars

- **WHEN** the organizer sets the weight of the collars to 0 kg
- **THEN** the inventory is accepted
