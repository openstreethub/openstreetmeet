# Spec Delta

## MODIFIED Requirements

### Requirement: Unranked athletes

Out-of-class athletes, guests and athletes without a bodyweight SHALL appear in
results with their lifts and total and SHALL hold no place in any ranking. An
athlete without a bodyweight SHALL have no RIS score. Entering their bodyweight
later SHALL rank them like any other athlete. A disqualified athlete SHALL appear in
results with their attempts, and SHALL hold no total, no RIS score and no place in
any ranking.

#### Scenario: Guest with best total

- **WHEN** a guest has the best total of the class
- **THEN** the first place goes to the best ranked non-guest

#### Scenario: Athlete not weighed

- **WHEN** an athlete without a bodyweight has the best total of the class
- **THEN** their total is shown, they hold no place in their class or across
  classes and have no RIS score, and first place goes to the best ranked weighed
  athlete

#### Scenario: Bodyweight entered late

- **WHEN** an athlete without a bodyweight has the best total of the class and
  is then weighed within their class
- **THEN** they take first place

#### Scenario: Disqualified athlete in the results

- **WHEN** an athlete with a good lift in every movement is disqualified
- **THEN** their attempts are shown, and they have no total, no RIS score and no
  place in their class or across classes
