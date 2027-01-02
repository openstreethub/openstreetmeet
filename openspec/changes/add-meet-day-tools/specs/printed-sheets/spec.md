# Spec Delta

## Purpose

Lets the officials continue the meet on paper when the computer fails, and post
the results in the venue.

## ADDED Requirements

### Requirement: Flight sheets

The app SHALL print, or save as PDF, a sheet per flight with each athlete's name,
weight class, bodyweight, equipment settings, attempts already declared or judged,
and empty boxes for the others. The sheet SHALL have one row per athlete and one
column per attempt of each lift of the meet. It SHALL work offline.

#### Scenario: Before the flight

- **WHEN** the user prints flight A after the weigh-in
- **THEN** the sheet holds the openers in lifting order and empty boxes for the
  other attempts

#### Scenario: Meet with two lifts

- **WHEN** the format is pull and dip with 2 attempts per lift
- **THEN** the sheet has two columns for the pull, two for the dip and none for the
  other lifts

#### Scenario: During the meet

- **WHEN** the user prints flight A after the muscle-ups
- **THEN** the sheet holds the muscle-up results and the time it was printed

### Requirement: Printed results

The app SHALL print, or save as PDF, the results by class and the ranking
across classes, in the language the user picks. The pages SHALL hold no bodyweight
and no date of birth.

#### Scenario: Results in the venue

- **WHEN** the meet is finished and the user prints the results
- **THEN** the pages hold every athlete's class, attempts, total and place
