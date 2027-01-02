# Spec Delta

## Purpose

Keeps a whole meet in one file that survives crashes and power cuts, can be
copied to a USB stick, and opens in later versions of the app.

## ADDED Requirements

### Requirement: One file per competition

A competition SHALL be saved as one JSON file, with no database, holding a meet
id, the platform number of the session, the meet, rules, inventory, entries and
event log, a schema version number, and the version of the app that last wrote it.

#### Scenario: Open on another computer

- **WHEN** the file is copied to another computer with the app and opened
- **THEN** the meet appears in the same state

### Requirement: Meet details

The meet SHALL hold its name, first and last day, city, country and organizing
federation. Only the name and the first day SHALL be required to run the meet. The
app SHALL refuse a blank or over 100 characters long text, a last day before the
first one, and a meet of more than 7 days.

#### Scenario: Local meet

- **WHEN** the organizer enters only a name and a first day
- **THEN** the meet can be run to the end

#### Scenario: Wrong year

- **WHEN** the organizer enters 2027-05-15 as the first day and 2028-05-16 as the last
- **THEN** the app refuses the days and says that the meet is too long

### Requirement: Platform number

The meet setup SHALL ask for the platform number of the session, starting at 1.
Every event recorded in that session SHALL carry it. The user SHALL be able to
change it later, and the events already recorded SHALL keep theirs.

#### Scenario: Copy for a second platform

- **WHEN** platform 1's file is copied, and the user sets the copy to platform 2
- **THEN** new events in the copy carry platform 2, and the earlier ones keep
  platform 1

#### Scenario: Second platform

- **WHEN** the organizer sets up a session as platform 2
- **THEN** every event it records carries platform 2

### Requirement: Save on every event

The app SHALL write the file after every event, before confirming the action to
the user. No user action SHALL be needed to save.

#### Scenario: Power cut

- **WHEN** the computer loses power right after an attempt is judged and
  confirmed
- **THEN** reopening the file shows that judgment

### Requirement: Atomic writes

A write SHALL never leave a partial file: the app SHALL write a temporary file
and replace the competition file in one step.

#### Scenario: Crash during write

- **WHEN** the app crashes in the middle of a write
- **THEN** the competition file holds either the previous or the new state, and
  opens

### Requirement: Timestamped backups

When the app saves the meet and the newest backup is 5 minutes old or more, or
there is none, it SHALL copy the file to a timestamped backup next to it. It
SHALL keep the newest 50 backups. When nothing is saved, no backup is made.

#### Scenario: Weigh-in before the first attempt

- **WHEN** an official saves a bodyweight before any attempt is declared, and
  the newest backup is 5 minutes old or more
- **THEN** the app makes a backup that holds this bodyweight

#### Scenario: Corrupted file

- **WHEN** the competition file is corrupted
- **THEN** the user can open the most recent backup from the app
- **AND** the corrupted file is kept under another name

### Requirement: One window per file

The app SHALL open a competition file in one window at a time on a computer. A
second window or a second copy of the app SHALL refuse to open it, say that it is
already open, and change nothing. A crash SHALL not leave the file blocked.

#### Scenario: File already open

- **WHEN** a meet is open and the user opens the same file again
- **THEN** the second window refuses it and no event of the first one is lost

#### Scenario: Open still refused after a save

- **WHEN** the first window has saved an event and the user opens the same file
  again
- **THEN** the second window still refuses it

#### Scenario: File opened through a link

- **WHEN** a meet is open and the user opens a symbolic link to its file
- **THEN** the second window refuses it

#### Scenario: Backup restored while the meet is open

- **WHEN** a meet is open and the user restores one of its backups in a second
  window
- **THEN** the restore is refused, and the file does not change

#### Scenario: Reopen after a crash

- **WHEN** the app crashes with a meet open and is started again
- **THEN** the meet opens without any manual step

### Requirement: Second backup folder

The user SHALL be able to choose a second folder for backups, such as a USB
stick. The app SHALL copy each backup there too, without ever blocking or
delaying an action during the meet. It SHALL keep the copies of each meet and
platform apart. A failed copy SHALL show a warning, and a missing folder SHALL
count as a failed copy rather than be created. The app SHALL warn when the
folder is on the same disk as the file.

#### Scenario: USB stick unplugged

- **WHEN** the USB stick is removed during the meet
- **THEN** the app warns that the second backup fails and attempts are still
  judged and saved

#### Scenario: USB stick shared by two platforms

- **WHEN** the files of platforms 1 and 2 are copied to the same USB stick
- **THEN** the USB stick holds the copies of both, kept apart

#### Scenario: Second folder on the same disk

- **WHEN** the user chooses a folder on the same disk as the competition file
- **THEN** the app warns that losing this disk would lose both

### Requirement: Last copy when the meet is closed

When the user closes the meet, the app SHALL copy it to the second folder once
more and wait for this copy. If the copy fails, the app SHALL let the user try
again or close anyway.

#### Scenario: Computer lost after the meet

- **WHEN** the second folder is on a USB stick and the meet is closed
- **THEN** the USB stick holds a file that opens with every result

#### Scenario: USB stick unplugged before closing

- **WHEN** the USB stick is missing when the user closes the meet
- **THEN** the app warns that the last copy failed, and the user can plug it
  back in and try again, or close anyway

### Requirement: Migration on open

Opening a file with an older schema version SHALL migrate it to the current
version and keep a copy of the original. Opening a file from a newer version
SHALL be refused with a message naming the required app version.

#### Scenario: Old file

- **WHEN** a file with schema version 1 is opened by an app at version 2
- **THEN** the meet opens and the original file is kept as a copy

#### Scenario: Newer file

- **WHEN** a file written by app 0.5 with schema version 2 is opened by an app at
  schema version 1
- **THEN** the app refuses it, says that it needs version 0.5 or newer, and leaves
  the file unchanged

### Requirement: Unknown data

The app SHALL refuse to open a file holding a field or an event it does not know,
rather than ignore it, and SHALL leave the file unchanged.

#### Scenario: Unknown field

- **WHEN** a file has a rule that the app does not know
- **THEN** the app refuses to open it and the file keeps the rule

### Requirement: Merge another platform

The app SHALL merge the event log and entries of another platform's file for the
same meet id. Events with the same id and the same content SHALL appear once.
The merge SHALL be refused, naming the platform, when two events share an id
but differ, and refused when the meet ids differ. It SHALL also be refused, naming
the athletes, when each file holds events for the same athlete that the other file
does not, or when one entry id names two different athletes.

#### Scenario: Athletes added in both files

- **WHEN** both files use the same entry id for a new athlete, and the two
  athletes have different names and dates of birth
- **THEN** the merge is refused, names both athletes, and neither file changes

#### Scenario: Athlete of only one file

- **WHEN** one file holds an athlete that the other does not
- **THEN** the merged file holds that athlete

#### Scenario: Backup restored on one platform

- **WHEN** platform 1's file is restored from a backup, and platform 2's file
  still holds the lost events and is merged before anything else is recorded
- **THEN** the lost events are back

#### Scenario: Two platforms

- **WHEN** platform 2's file is merged into platform 1's
- **THEN** results include both platforms' athletes and no event is duplicated

#### Scenario: Same platform number in two files

- **WHEN** two files set up as platform 1 are merged
- **THEN** the merge is refused with a message naming platform 1, and neither
  file changes

#### Scenario: Athlete recorded in both files

- **WHEN** a dip of the same athlete was judged in both files since the copy
- **THEN** the merge is refused, names the athlete, and neither file changes

#### Scenario: Different meet

- **WHEN** a file from another meet is merged
- **THEN** the merge is refused

### Requirement: Rules and plates in a merge

The merge SHALL be refused when the files start with different rules, or when
the rules changed in both files during the meet. It SHALL keep the meet details
and the plates of the file that receives the merge.

#### Scenario: Rules changed in both files

- **WHEN** both files record a rule change that the other does not hold
- **THEN** the merge is refused, and neither file changes

#### Scenario: Plates of each platform

- **WHEN** platform 2's file holds other plates than platform 1's and is merged
  into it
- **THEN** platform 1's file keeps its own plates

### Requirement: Entries that differ in a merge

When the two files hold different data for the same athlete, such as a bodyweight,
the merge SHALL keep the data of the platform the athlete lifts on. It SHALL first
list each difference with the value it keeps, and change nothing until the user
confirms. It SHALL be refused, naming the athlete, when the files disagree on that
platform or when neither file comes from it.

#### Scenario: Bodyweight corrected in one file

- **WHEN** an athlete of platform 2 weighs 72.4 kg in platform 2's file and 74.2 kg
  in platform 1's, and the user confirms the merge
- **THEN** the merged file holds 72.4 kg

#### Scenario: Bodyweight recorded in one file

- **WHEN** only one of the two files holds a bodyweight for an athlete, whichever
  platform they lift on
- **THEN** the merged file holds this bodyweight, and the merge does not list it
  as a difference

#### Scenario: Name corrected in one file

- **WHEN** the files hold the same date of birth but a different name for an
  athlete
- **THEN** the merge lists the difference, and keeps the name of the platform
  the athlete lifts on

#### Scenario: Athlete moved to another platform in one file

- **WHEN** one file has an athlete on platform 1 and the other on platform 2
- **THEN** the merge is refused, names the athlete, and neither file changes

### Requirement: Order of events across sessions

An event SHALL always replay after every event its session already held when it
was recorded, whatever the platform numbers and the computers' clocks.

#### Scenario: Weigh-in on the other computer

- **WHEN** platform 2 records an opener of 40 kg, its file is opened on platform 1,
  and the opener is changed to 45 kg and judged good there
- **THEN** the best lift is 45 kg

### Requirement: Works offline

Every feature except the OpenStreetlifting athlete search SHALL work with no
network.

#### Scenario: No network at the venue

- **WHEN** the computer has no network
- **THEN** setup, registration by hand or CSV, weigh-in, scoring table, results
  and export all work
