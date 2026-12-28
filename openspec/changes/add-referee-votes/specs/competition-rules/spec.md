# Spec Delta

## MODIFIED Requirements

### Requirement: Preset no lift reasons

Both presets SHALL offer these reasons for a no lift, drawn from FR §6 and FNSL
§11:

- every lift: failed attempt, signal, downward motion, time limit, forbidden
  equipment;
- muscle-up: lockout, kipping, loss of control, scapula movement, false grip,
  bent arms, chicken wing;
- pull: kipping, scapula movement, and chin height with the FNSL preset only;
- dip: lockout, kipping, loss of control, shoulder depth, hip depth;
- squat: lockout, depth, foot movement, spotter contact, arm support, pause in
  the descent, dropped barbell.

#### Scenario: Preset reasons for the dip

- **WHEN** the organizer applies either preset
- **THEN** the dip offers "shoulder depth" and does not offer "chicken wing"

#### Scenario: Preset reasons for the pull

- **WHEN** the organizer applies the FNSL preset, then the FinalRep preset
- **THEN** the pull offers "chin height" with the first and not with the second
