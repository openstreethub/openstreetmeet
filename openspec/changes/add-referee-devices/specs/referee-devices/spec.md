# Spec Delta

## Purpose

Lets the referees vote from their own device and shows the result at once, while
the table can still correct it.

## ADDED Requirements

### Requirement: Referee positions

With three referees, a device SHALL join as left, front or right referee, and with
one referee as front only. It SHALL need a code that works once and the approval of
the table. A position SHALL belong to one device at a time. The table SHALL be able
to give a position to another device during the meet.

#### Scenario: Position already taken

- **WHEN** a second device asks for the front position
- **THEN** the table is asked whether it replaces the first one

#### Scenario: Meet with one referee

- **WHEN** the rules set one referee
- **THEN** only the front position can be joined and its vote gives the result

#### Scenario: Phone battery empty

- **WHEN** the left referee's phone dies and the table approves another one as
  left
- **THEN** the new phone votes for the current attempt

### Requirement: Voting

A referee SHALL vote white, or red with one of the reasons the rules offer for the
lift. When the rules do not require a reason, the referee MAY leave it out. The page
SHALL show the athlete, the lift and the load. A referee SHALL be able to change
their vote until the last vote is in.

#### Scenario: Red without a reason

- **WHEN** the rules require a reason and a referee picks red without one
- **THEN** the vote is not sent and the page asks for the reason

#### Scenario: Wrong button

- **WHEN** a referee sends white, then red for "Kipping" before the others have
  voted
- **THEN** only the red counts

### Requirement: Votes for the current attempt only

A vote SHALL count only for the attempt that was on the referee's screen. The
laptop SHALL refuse a vote that arrives once that attempt is no longer current or
is already judged, unless the table asked for a new vote on it.

#### Scenario: Late vote

- **WHEN** a vote for A's attempt arrives after the table has moved to B
- **THEN** it is refused and B has no vote

### Requirement: Votes hidden until all are in

Until every vote is in, every screen SHALL show only who has voted, never a
vote. This SHALL include the scoring table and the other referees.

#### Scenario: Two votes in

- **WHEN** two of the three referees have voted
- **THEN** the table sees who is missing and no color

### Requirement: Result shown at once

When the last vote arrives, the app SHALL judge the attempt with the voting rule,
save it with its votes, then show the result and the votes on every screen, with no
action of the table.

#### Scenario: Last vote in

- **WHEN** two whites and one red are in and the rule gives a good lift
- **THEN** the attempt is judged a good lift, its three votes are kept, and the
  audience sees them without any action of the table

### Requirement: Votes corrected by the table

The table SHALL be able to correct a result given by votes, or to ask the referees
to vote again on an attempt already judged. The result SHALL stay until the new
votes are all in. The log SHALL keep the first result and the correction.

#### Scenario: Wrong vote by mistake

- **WHEN** a referee pressed red by mistake, the audience saw a no lift, and the
  table asks for a new vote that gives a good lift
- **THEN** the attempt reads good lift on every screen that shows it, and the log
  holds both results with their votes

### Requirement: Judging without the devices

The table SHALL be able to enter a result by hand at any time, whatever the votes
received.

#### Scenario: Network down

- **WHEN** the network fails before the last vote
- **THEN** the table enters the result by hand and the meet continues

### Requirement: Start timer from the front device

The device of the front referee SHALL be able to start the start timer of the
current attempt. The table SHALL still be able to start, stop and reset it. When
both start it, the first start SHALL count.

#### Scenario: Platform ready

- **WHEN** the front referee starts the timer from their device
- **THEN** the countdown runs on the scoring table and the audience view

#### Scenario: Both press start

- **WHEN** the table starts the timer 1 second after the front referee
- **THEN** the countdown is not started again

### Requirement: Appeal warning

The rules SHALL set for how many reds an appeal is admissible, and MAY set no limit.
A no lift reason MAY hold its own number, used when a red holds that reason.
When an attempt's votes make an appeal inadmissible, the app SHALL say why and
SHALL still let the officials record it. Without votes, it SHALL not warn.

#### Scenario: Three reds

- **WHEN** an appeal is recorded for an attempt with three reds, with the FinalRep
  preset
- **THEN** the table is warned and can still record the appeal

### Requirement: Appeal limits of the presets

The FinalRep 2027.1 preset SHALL admit an appeal with one red, and with two when one
of them is for shoulder depth in the dip, or for lockout or depth in the squat
(FR §4.1f). The FNSL March 2026 preset SHALL admit one with one or two reds
(FNSL §10.2).

#### Scenario: Two reds in the squat

- **WHEN** an appeal is recorded for a squat with one red for "Depth" and one for
  "Foot movement", with the FinalRep preset
- **THEN** the table is not warned

### Requirement: Screen kept on

Before voting starts, the page SHALL ask the referee to turn off the automatic
lock of their device. After an unlock, it SHALL show the current attempt at once.

#### Scenario: Phone locked

- **WHEN** a referee unlocks their phone two attempts later
- **THEN** the page shows the attempt that is current now
