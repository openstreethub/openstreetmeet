# Spec Delta

## ADDED Requirements

### Requirement: Skipped attempts

The table SHALL be able to skip an attempt that is not judged, whether or not it
was declared. A skipped attempt SHALL have no load and no record flag, SHALL not be
in the lifting order and SHALL get no proposed load. Its load SHALL not be
corrected. Declaring it again SHALL undo the skip. The next declaration SHALL be
compared with the last attempt that was not skipped.

#### Scenario: Declared attempt skipped

- **WHEN** an athlete declared a 3rd squat at 180 kg and skips it
- **THEN** the 3rd squat has no load and is not in the lifting order

#### Scenario: No load proposed after a skip

- **WHEN** attempt 1 was judged good and the athlete skips attempt 2 before
  declaring it
- **THEN** no load is proposed for attempt 2

#### Scenario: Attempt after a skip

- **WHEN** attempt 1 was 40 kg, attempt 2 was declared at 50 kg then skipped, and
  attempt 3 is declared at 45 kg
- **THEN** the declaration is accepted

#### Scenario: Skip undone

- **WHEN** a skipped attempt is declared again
- **THEN** it is back in the lifting order

#### Scenario: Judged attempt skipped

- **WHEN** the table skips an attempt already judged
- **THEN** the skip is refused

#### Scenario: Load of a skipped attempt corrected

- **WHEN** the table corrects the load of a skipped attempt
- **THEN** the correction is refused

### Requirement: Withdrawal from the meet

The table SHALL be able to withdraw an athlete, with an optional reason. All
their attempts not yet judged SHALL be out of the lifting order, and new
declarations SHALL be refused. Their results SHALL stay, and a complete total
SHALL keep its place. The table SHALL be able to reverse a withdrawal, which
restores the declarations made before it without checking them again.

#### Scenario: Injured before the last squat

- **WHEN** an athlete with a good lift in every movement withdraws before their
  3rd squat
- **THEN** they are out of the lifting order and keep their total and place

#### Scenario: Injured before the squat

- **WHEN** an athlete withdraws before their 1st squat in a full-total meet
- **THEN** they have no total and no place

#### Scenario: Declaration after a withdrawal

- **WHEN** a load is declared for an athlete who has withdrawn
- **THEN** the declaration is refused

#### Scenario: Withdrawal reversed

- **WHEN** an athlete with a squat declared at 180 kg withdraws by mistake and the
  table reverses it
- **THEN** the squat is declared at 180 kg again

### Requirement: Disqualification

The officials SHALL be able to disqualify an athlete, giving the official's name
and a reason. A disqualified athlete SHALL leave the lifting order, keep their
attempts visible, and hold no total and no place. New declarations SHALL be
refused. Their lifts SHALL no longer raise the pending record attempts of other
athletes. The officials SHALL be able to reverse it, with a name and a reason.

#### Scenario: Disqualified for conduct

- **WHEN** the leader of a class is disqualified for conduct
- **THEN** their attempts stay visible and the next athlete takes first place

#### Scenario: Disqualification without a reason

- **WHEN** an athlete is disqualified without a reason
- **THEN** the disqualification is refused

#### Scenario: Disqualification reversed

- **WHEN** the officials reverse the disqualification of an athlete who led their
  class
- **THEN** the athlete has their total and first place again

#### Scenario: Record of a disqualified athlete

- **WHEN** B's record pull was raised from 60 kg to 61.25 kg after A's good lift, B
  has not lifted yet, and A is disqualified
- **THEN** B's declaration reads 60 kg again

#### Scenario: Raised attempt already judged

- **WHEN** B's record pull was raised to 61.25 kg and judged, and A is then
  disqualified
- **THEN** B's attempt still reads 61.25 kg

## MODIFIED Requirements

### Requirement: Event log is the source of truth

The system SHALL record attempts as an append-only log of events: declared,
declaration forced, load corrected, judged, judgment corrected, retake granted,
appeal, jury override, rule change, attempt skipped, withdrawal, withdrawal reversed,
disqualification, and disqualification reversed. Each event SHALL carry an id, a
timestamp and the platform. The state of every attempt SHALL be computed from the
log; no event SHALL be edited or deleted.

#### Scenario: Undo a judgment

- **WHEN** a "good lift" was entered by mistake and the table corrects it to "no
  lift"
- **THEN** the log holds both events and the attempt reads "no lift"

#### Scenario: Mistyped load

- **WHEN** the table typed 190 kg for a 3rd squat declared at 180 kg and
  corrects the load to 180 kg
- **THEN** the log holds both events and the 3rd squat reads 180 kg

### Requirement: Head judge override

The head judge SHALL be able to force a refused declaration. The override SHALL
record the official's name, as free text, and a reason; both SHALL be required.
A declaration for an attempt already judged, beyond the attempts per lift, or for
an athlete who has withdrawn or is disqualified SHALL not be forced.

#### Scenario: Forced declaration

- **WHEN** a declaration is refused and the head judge forces it with their name
  and a reason
- **THEN** the attempt is declared and the log holds the override with the name
  and the reason

#### Scenario: Override without a name

- **WHEN** the head judge forces a refused declaration with a reason but no name
- **THEN** the override is refused

#### Scenario: Judged attempt forced

- **WHEN** a declaration is refused because its attempt is already judged
- **THEN** the head judge cannot force it

#### Scenario: Withdrawn athlete forced

- **WHEN** a declaration is refused because the athlete has withdrawn
- **THEN** the head judge cannot force it

### Requirement: Default next attempt

The system SHALL propose a next attempt when it is neither declared nor skipped: the
previous load plus the minimum jump after a good lift, or the same load after a no
lift. When the previous attempt has no load, the last one declared before it SHALL
be used. No load SHALL be proposed for an athlete who has withdrawn or is
disqualified.

#### Scenario: After a no lift

- **WHEN** attempt 1 at 30 kg is judged no lift and attempt 2 is not declared
- **THEN** the proposed attempt 2 is 30 kg

#### Scenario: After a good lift

- **WHEN** the dip minimum jump is 1.25 kg, attempt 1 at 30 kg is judged good and
  attempt 2 is not declared
- **THEN** the proposed attempt 2 is 31.25 kg

#### Scenario: Athlete out of the meet

- **WHEN** attempt 1 was judged good and the athlete withdraws or is disqualified
- **THEN** no load is proposed for attempt 2
