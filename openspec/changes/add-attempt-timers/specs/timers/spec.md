# Spec Delta

## Purpose

Helps the officials apply the time limits of the meet, without ever deciding in
their place.

## ADDED Requirements

### Requirement: Configurable durations

The rules SHALL hold the time to start an attempt, the time to declare the next
attempt, the rest between two attempts of a lift and the rest between two lifts.
Each SHALL be editable and MAY be off. A timer that is off SHALL not be shown.

#### Scenario: Local meet without a declaration limit

- **WHEN** the organizer turns off the time to declare
- **THEN** no declaration timer is shown and no athlete is flagged for it

#### Scenario: Two minutes to start

- **WHEN** the organizer sets the time to start to 120 seconds
- **THEN** the start timer counts down from 120 seconds

### Requirement: Start timer

The table SHALL start, stop and reset the timer of the current attempt with the
keyboard. When it ends, the app SHALL show it and SHALL not judge the attempt.
Moving to another attempt SHALL reset it.

#### Scenario: Time runs out

- **WHEN** the start timer reaches zero
- **THEN** the screen shows that the time is over and the attempt has no result

#### Scenario: Loading problem

- **WHEN** the table resets the timer after a loading mistake
- **THEN** the athlete gets the full time again

### Requirement: Start timer for the audience

The audience view SHALL show the start timer while it runs. The organizer SHALL be
able to turn this off for the meet. It SHALL be on by default. Starting the timer
SHALL replace a result still on the view with the current lifter, even when the
countdown is off.

#### Scenario: Countdown hidden from the audience

- **WHEN** the organizer turns off the countdown for the audience
- **THEN** the table still sees the start timer and the audience view does not

#### Scenario: Next athlete called early

- **WHEN** a result stays 5 seconds and the table starts the next athlete's timer
  after 3 seconds
- **THEN** the view shows the next athlete at once

### Requirement: Declaration timer

The time to declare SHALL run from the judgment of an athlete's attempt until
their next declaration. When it ends, the app SHALL flag the athlete, and the
table SHALL accept the proposed load with one key or type the athlete's load. The
app SHALL never declare a load by itself.

#### Scenario: Proposed load accepted

- **WHEN** an athlete's time to declare ends after a good dip at 40 kg with a
  minimum jump of 1.25 kg, and the table accepts the proposed load
- **THEN** the next dip is declared at 41.25 kg

#### Scenario: Load given in time but typed late

- **WHEN** the time ends and the table types the load the athlete had announced
- **THEN** that load is declared

#### Scenario: Skipped attempt

- **WHEN** the athlete skips their next attempt
- **THEN** no declaration timer runs for it

### Requirement: Load given after the time to declare

When a load is declared or changed after the time to declare has ended, the app
SHALL show how long ago it ended and SHALL let the table accept the load. It SHALL
ask for no official's name or reason. The other checks on the load SHALL still
apply.

#### Scenario: Change after the time

- **WHEN** an athlete declared 45 kg in time, the time to declare ended 2 minutes
  ago, and the table changes the load to 47.5 kg
- **THEN** the table sees that the time ended 2 minutes ago and can accept 47.5 kg
  or keep 45 kg

#### Scenario: Change in time

- **WHEN** an athlete changes their load before the time to declare ends
- **THEN** the load is changed without a warning

### Requirement: Attempts open until the call

The rules SHALL be able to keep an attempt of a lift open to changes until the
athlete is called, whatever the time to declare. Its limit on the number of changes
SHALL still apply.

#### Scenario: Third squat changed late

- **WHEN** the rules keep the 3rd squat open and an athlete who is not called yet
  changes it 8 minutes after their 2nd squat
- **THEN** the load is changed without a warning

### Requirement: Rest between attempts

The app SHALL warn when the current lifter's rest since their last judged attempt
is shorter than the rules require, and show the time left. The table SHALL be able
to continue anyway.

#### Scenario: Small flight

- **WHEN** the rest between attempts is 6 minutes and the next lifter was judged 4
  minutes ago
- **THEN** the table sees that 2 minutes are left and can still call them

### Requirement: Timers after a restart

After the app restarts, the declaration and rest timers SHALL continue from the
time of the judgment. The start timer SHALL be stopped at its full duration.

#### Scenario: App restarted

- **WHEN** the app restarts 1 minute after a judgment and the time to declare is 3
  minutes
- **THEN** the athlete has 2 minutes left

### Requirement: Timer durations of the presets

The FinalRep 2027.1 preset SHALL hold 60 seconds to start (FR §1j), 3 minutes to
declare (FR §5d), 6 minutes between attempts (FR §1l) and no rest between lifts. It
SHALL keep the 3rd squat open until the call (FR §5f).
The FNSL March 2026 preset SHALL hold 60 seconds, 3 minutes, 6 minutes, and 20
minutes between lifts (FNSL §9.2-9.3), and SHALL keep no attempt open.

#### Scenario: Rest between lifts

- **WHEN** an athlete finished their pulls 15 minutes ago and is called for their
  1st dip
- **THEN** the FNSL preset gives a rest warning and the FinalRep preset does not
