# Spec Delta

## Purpose

The screen the scoring table uses during the meet: who lifts now, what to load,
record declarations and judgments, and fix mistakes.

## ADDED Requirements

### Requirement: Current lifter and next

The scoring table SHALL show the current lifter, their attempt and load, the
plates to load, and the next lifters for the selected day, flight and lift of the
session's platform.

#### Scenario: After a judgment

- **WHEN** the current attempt is judged
- **THEN** the screen moves to the next lifter in the computed order

### Requirement: One platform per scoring table

The scoring table SHALL record events only for athletes whose flight is on the
session's platform. It SHALL refuse any other athlete and name their platform.
Moving a flight to the session's platform SHALL let it record that flight.

#### Scenario: Athlete of another platform

- **WHEN** the session of platform 1 judges or declares an attempt of an athlete
  who lifts on platform 2
- **THEN** it is refused with a message naming platform 2, and the log does not
  change

#### Scenario: Computer of platform 2 breaks

- **WHEN** the last copy of platform 2's file is merged into platform 1's and
  the user moves flight C from platform 2 to platform 1
- **THEN** the scoring table of platform 1 continues flight C with its attempts

### Requirement: Next flight preview

The scoring table SHALL show the first lifters of the next flight, with their
attempt and load, while the current flight is still lifting. The preview SHALL
use the computed lifting order and SHALL not change the selected flight.

#### Scenario: Flight B warming up

- **WHEN** flight A is on its last round of dips and flight B has declared its
  openers
- **THEN** the preview shows the first dips of flight B in lifting order

#### Scenario: No next flight

- **WHEN** the last flight of the day is on its last lift
- **THEN** the preview says that no flight follows

### Requirement: Declare and judge with the keyboard

The user SHALL declare loads and judge attempts (good lift, no lift with
optional reason) without a mouse. The reason SHALL be picked from the reasons
the rules offer for that lift, or typed.

#### Scenario: Keyboard judgment

- **WHEN** the user presses the "good lift" shortcut
- **THEN** the current attempt is judged good and saved

#### Scenario: Typed no lift reason

- **WHEN** the user judges a dip no lift and types a reason that is not in the
  list
- **THEN** the attempt is a no lift and the history shows the typed reason

### Requirement: Refusal shown with the rule

A refused declaration SHALL show the rule it breaks, translated, and offer the
head-judge override with required fields for the official's name and the
reason. The name field SHALL start with the last name entered in the session.

#### Scenario: Refused jump

- **WHEN** a declaration breaks the minimum jump
- **THEN** the screen shows the rule and its value and the override option

### Requirement: Corrections, retakes and appeals

The user SHALL correct any past judgment or declaration, grant a retake, record
an appeal and its outcome, and record a jury override from the scoring table.
Each SHALL show in an event history. The table SHALL show each athlete's
appeals left, and SHALL mark a declaration flagged for review after a reversed
judgment.

#### Scenario: Fix a judgment

- **WHEN** the user corrects a past judgment
- **THEN** totals, places and order update and the history shows the correction

#### Scenario: Appeal with none left

- **WHEN** the user records an appeal for an athlete with no appeal left
- **THEN** the screen refuses it and shows that the athlete has none left

#### Scenario: Review after a won appeal

- **WHEN** an appeal turns attempt 1 into a good lift and attempt 2 is already
  declared at the same load
- **THEN** attempt 2 is marked for review and the user can re-declare it

### Requirement: Skips, withdrawals and disqualifications

The user SHALL skip an attempt, withdraw an athlete and reverse it, and disqualify an
athlete and reverse it, from the scoring table. A withdrawal and a disqualification
SHALL ask for a confirmation that names the athlete. Each SHALL show in the event
history.

#### Scenario: Attempt skipped

- **WHEN** the user skips the current attempt
- **THEN** the screen moves to the next lifter and no result is recorded

#### Scenario: Wrong athlete withdrawn

- **WHEN** the user withdraws the wrong athlete and reverses it
- **THEN** the athlete is back in the order with their declared loads

#### Scenario: Disqualification without a name

- **WHEN** the user disqualifies an athlete without the official's name
- **THEN** the screen refuses it and asks for the name

### Requirement: Record flag

The user SHALL mark a declaration as a record attempt.

#### Scenario: Micro-jump

- **WHEN** the user declares a 0.5 kg jump with the record flag
- **THEN** the declaration is accepted

### Requirement: Responsive at the table

Every action on the scoring table SHALL recompute and update the screen within
100 ms for a meet of 500 athletes, not counting the file write. The write time
SHALL be measured and reported apart; the competition file SHALL be on a local
disk.

#### Scenario: Large meet

- **WHEN** a 500-athlete meet is open and an attempt is judged
- **THEN** the next lifter shows within 100 ms after the file write returns
