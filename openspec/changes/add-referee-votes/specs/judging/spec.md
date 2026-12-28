# Spec Delta

## Purpose

Works out the result of an attempt from the votes of the referees, with the
voting rule the organizer chose for the meet.

## ADDED Requirements

### Requirement: Referee votes

A judgment SHALL be able to hold one vote per referee of the meet. Each vote SHALL
be white (valid) or red (invalid), and a red MAY hold a reason. The result SHALL be
computed only once every referee has voted.

#### Scenario: Votes kept with the result

- **WHEN** two of the three referees give a white and one gives a red for "Kipping"
- **THEN** the judgment holds the three votes and the reason of the red

#### Scenario: Missing vote

- **WHEN** the meet has three referees and only two have voted
- **THEN** the votes give no result

### Requirement: Editable voting rule

The rules SHALL hold the number of referees, one or three, the default number of
reds that gives a no lift, and whether a red needs a reason. Any no lift reason of
a lift MAY hold its own number of reds. The organizer SHALL be able to edit each
value, with or without a preset. A number of reds below one or above the number of
referees SHALL be refused.

#### Scenario: Meet with one referee

- **WHEN** the organizer sets one referee and one red for a no lift
- **THEN** a single white vote gives a good lift and a single red vote a no lift

#### Scenario: Organizer adds an exception

- **WHEN** two reds give a no lift and the organizer sets "Kipping" in the pull to
  one red
- **THEN** one red for "Kipping" is a no lift in the pull and a good lift in the dip

#### Scenario: More reds than referees

- **WHEN** the organizer sets one referee while a reason needs two reds
- **THEN** the rules are refused with that reason named

#### Scenario: Reason renamed

- **WHEN** "Chicken wing" needs one red and the organizer renames it to "Uneven
  elbows"
- **THEN** one red for "Uneven elbows" is a no lift

### Requirement: Result from the votes

Each red SHALL need the number of reds of its reason, or the default number when
its reason has none. The attempt SHALL be a no lift when the total number of reds,
whatever their reasons, reaches the number needed by at least one of them, and a
good lift otherwise.

#### Scenario: One red is enough

- **WHEN** one red gives a no lift and one referee gives a red for "Kipping"
- **THEN** the attempt is a no lift

#### Scenario: Reason that needs two reds

- **WHEN** one red gives a no lift, "Shoulder depth" in the dip needs two, and
  one referee gives a red for "Shoulder depth"
- **THEN** the dip is a good lift

#### Scenario: Two reds for different reasons

- **WHEN** two reds give a no lift, and one referee gives a red for "Kipping" and
  another for "Lockout"
- **THEN** the attempt is a no lift

#### Scenario: Two reds for reasons that each need two

- **WHEN** "Lockout" and "Depth" in the squat each need two reds, and one referee
  gives a red for "Lockout" and another for "Depth"
- **THEN** the squat is a no lift

#### Scenario: Reason that needs one red

- **WHEN** two reds give a no lift, "Chicken wing" in the muscle-up needs one,
  and one referee gives a red for "Chicken wing"
- **THEN** the muscle-up is a no lift

### Requirement: Red without a reason

When the rules require a reason, a red without one SHALL be refused. Otherwise it
SHALL be accepted and need the default number of reds. A reason typed by hand SHALL
also need the default number.

#### Scenario: Reason required

- **WHEN** the rules require a reason and a referee gives a red without one
- **THEN** the vote is refused

#### Scenario: Reason optional

- **WHEN** the rules do not require a reason, two reds give a no lift, and two
  referees give a red without a reason
- **THEN** the attempt is a no lift

### Requirement: Voting rule changed during the meet

A result SHALL come from the voting rule in force when the attempt was judged. A
later change of the voting rule SHALL apply only to the attempts judged after it.

#### Scenario: Stricter rule after the first dips

- **WHEN** a dip with one red was judged a good lift because two reds were needed,
  and the organizer then sets one red for a no lift
- **THEN** that dip stays a good lift, and the next dip with one red is a no lift

### Requirement: Result without votes

The table SHALL be able to enter a result without votes, so that a referee
device that stops working never blocks the meet.

#### Scenario: Referee device disconnected

- **WHEN** a referee's vote does not arrive and the table enters good lift
- **THEN** the attempt is a good lift and its judgment holds no votes

### Requirement: Voting rules of the presets

Both shipped presets SHALL set three referees and require a reason for a red. The
FinalRep 2027.1 preset SHALL need one red for a no lift, and two for shoulder depth
in the dip, and for lockout and depth in the squat (FR §4.2b-c). The FNSL March 2026
preset SHALL need two reds for a no lift, and one for the chicken wing in the
muscle-up, the chin height in the pull, and a missed signal in every lift
(FNSL §10.1).

#### Scenario: Same votes, different presets

- **WHEN** one of the three referees gives a red for "Kipping"
- **THEN** the attempt is a no lift with the FinalRep preset and a good lift with
  the FNSL preset

#### Scenario: Chin below the bar

- **WHEN** one of the three referees gives a red for "Chin height" in the pull,
  with the FNSL preset
- **THEN** the pull is a no lift
