# Spec Delta

## Purpose

Shows final results at the venue and, if the organizer agrees, prepares the
files OpenStreetlifting imports, so results reach the public rankings without
retyping.

## ADDED Requirements

### Requirement: Results page

The app SHALL show results per class and the ranking across classes, with every
attempt, best lifts, total and place, and mark bomb-outs, guests, disqualified,
withdrawn and out-of-class athletes, and athletes without a bodyweight.

#### Scenario: Bomb-out shown

- **WHEN** an athlete bombed out
- **THEN** the results show their attempts, no total and no place

### Requirement: Organizer consent

The app SHALL prepare files for OpenStreetlifting only after the organizer
agrees, for that meet. It SHALL first say that names, sex, country, bodyweights,
attempts and places become public, under the CC0 public domain dedication. The
choice SHALL be off by default and stored with the meet. The organizer SHALL also
confirm that the athletes were told.

#### Scenario: No consent

- **WHEN** the organizer has not agreed
- **THEN** no file for OpenStreetlifting is created and the results page still
  works

### Requirement: Files for OpenStreetlifting

The app SHALL create one zip holding `competition.toml` and `entries.csv` in the
OpenStreetlifting import format, and a list of the linked athletes with their
slugs. It SHALL hold no date of birth. Before creating the zip, the app SHALL list
the missing information, such as the country of the meet or an athlete who neither
lifted nor withdrew, and SHALL name each athlete left out with the reason.

#### Scenario: Export

- **WHEN** the organizer has agreed and exports a finished meet
- **THEN** the two files import into OpenStreetlifting without edits

#### Scenario: Failed bodyweight attempt

- **WHEN** an athlete failed a muscle-up at 0 kg and did not declare the next one
- **THEN** `entries.csv` holds `0x` for the first and an empty cell for the second

#### Scenario: Missing country

- **WHEN** the meet has no country
- **THEN** the app asks for it and creates no zip

### Requirement: Status of the exported athletes

Each exported athlete SHALL have the first status that applies: disqualified for
conduct when the officials disqualified them, no-show when they withdrew without a
judged attempt, disqualified for bodyweight when they are out of class,
disqualified as bombed when they have no total, and competed otherwise. Only
athletes who competed SHALL have a place.

#### Scenario: No-show

- **WHEN** an athlete withdrew and none of their attempts was judged
- **THEN** `entries.csv` holds the status `no_show` and no place

#### Scenario: Injured before the squat

- **WHEN** an athlete lifted every movement but the squat, then withdrew
- **THEN** they are exported as bombed, with their good lifts and no total

### Requirement: Guests in the export

Guests SHALL be exported in a division of their own, named after the division they
entered, and ranked among guests only. The places of the other athletes SHALL not
change.

#### Scenario: Guest with the best total

- **WHEN** a guest in Open has the best total of their class
- **THEN** they are first of the division "Open Guest", and the best athlete who is
  not a guest is first of "Open"

### Requirement: Athletes left out of the export

Athletes without a bodyweight who have a total SHALL be left out of the files, since
they hold no place and OpenStreetlifting refuses a total without one. Their results
SHALL stay in the app.

#### Scenario: Athlete never weighed

- **WHEN** the organizer exports a meet where an athlete with a total has no
  bodyweight
- **THEN** the app names the athlete and the reason, and the zip holds everyone else

### Requirement: Athlete who refuses publication

The export SHALL replace the name of an athlete who refuses publication with a
label that is unique across meets, and SHALL leave out their country, bodyweight
and slug. It SHALL keep their attempts, total and place, so that the other places
stay correct. The app SHALL say that the results may still identify the athlete.

#### Scenario: Second place refuses publication

- **WHEN** the athlete in second place refuses publication
- **THEN** the zip does not hold their name, and the places still read 1, 2, 3

### Requirement: Sending the files by email

The app SHALL open an email draft to OpenStreetlifting in the user's mail
program, show the zip to attach, and show the address for users without a mail
program. The app SHALL send nothing by itself. The zip SHALL be created offline
and stay available to send later.

#### Scenario: Send after the meet

- **WHEN** the zip was created offline and the organizer later has a connection
- **THEN** they can open the draft and attach the same zip

#### Scenario: No mail program

- **WHEN** the computer has no mail program
- **THEN** the app shows the address and where the zip is
