mod common;

use std::num::NonZeroU8;

use chrono::NaiveDate;
use common::rules;
use osm_domain::{
    AthleteStatus, AttemptId, AttemptTable, Declaration, Entry, EntryId, Event, EventId, EventKind,
    Flight, Judgment, Lift, Mass, RuleViolation, Sex, WeightClass, class_places, lifting_order,
    validate_declaration,
};

const ATHLETE: EntryId = EntryId(1);
const FULL_TOTAL: [Lift; 4] = [Lift::MuscleUp, Lift::Pull, Lift::Dip, Lift::Squat];
const FLIGHT: Flight = Flight {
    day: NonZeroU8::MIN,
    platform: 1,
    letter: 'A',
};

fn entry() -> Entry {
    Entry {
        id: ATHLETE,
        name: "Alves".to_owned(),
        sex: Sex::M,
        weight_class: WeightClass::UpTo(Mass::from_grams(73_000)),
        date_of_birth: NaiveDate::default(),
        division: "Open".to_owned(),
        guest: false,
        bodyweight: Some(Mass::from_grams(70_000)),
        flight: Some(FLIGHT),
    }
}

const fn declaration(lift: Lift, number: u8, grams: i32) -> Declaration {
    Declaration {
        attempt: AttemptId {
            entry: ATHLETE,
            lift,
            number: NonZeroU8::new(number).unwrap(),
        },
        load: Mass::from_grams(grams),
        targets_record: false,
    }
}

const fn declared(lift: Lift, number: u8, grams: i32) -> EventKind {
    EventKind::Declared(declaration(lift, number, grams))
}

/// Returns a good first attempt in each lift.
fn good_lifts(lifts: &[Lift]) -> impl Iterator<Item = EventKind> {
    lifts.iter().flat_map(|&lift| {
        let declaration = declaration(lift, 1, 50_000);
        [
            EventKind::Declared(declaration),
            EventKind::Judged {
                attempt: declaration.attempt,
                judgment: Judgment::GoodLift,
            },
        ]
    })
}

fn withdrawn() -> EventKind {
    EventKind::Withdrawn {
        entry: ATHLETE,
        reason: Some("Shoulder injury".to_owned()),
    }
}

fn replay(kinds: impl IntoIterator<Item = EventKind>) -> AttemptTable {
    let events: Vec<_> = (1..)
        .zip(kinds)
        .map(|(seq, kind)| Event {
            id: EventId { platform: 1, seq },
            timestamp_ms: i64::from(seq),
            kind,
        })
        .collect();
    common::replay(&[entry()], &rules(FULL_TOTAL), &events)
}

fn squat_order(attempts: &AttemptTable) -> Vec<AttemptId> {
    let rules = rules(FULL_TOTAL);
    lifting_order(&[entry()], attempts, &rules, FLIGHT, Lift::Squat)
}

fn total_and_place(attempts: &AttemptTable) -> (Option<Mass>, Option<usize>) {
    let rules = rules(FULL_TOTAL);
    let places = class_places(&[entry()], attempts, &rules);
    (
        attempts.total(ATHLETE, &rules.format),
        places.get(&ATHLETE).copied(),
    )
}

#[test]
fn keeps_total_and_place_after_withdrawal() {
    let attempts = replay(good_lifts(&FULL_TOTAL).chain([
        declared(Lift::Squat, 2, 60_000),
        declared(Lift::Squat, 3, 70_000),
        withdrawn(),
    ]));

    assert_eq!(squat_order(&attempts), []);
    assert_eq!(
        total_and_place(&attempts),
        (Some(Mass::from_grams(200_000)), Some(1))
    );
}

#[test]
fn gives_no_total_or_place_when_withdrawn_before_squat() {
    let upper_body = [Lift::MuscleUp, Lift::Pull, Lift::Dip];
    let attempts =
        replay(good_lifts(&upper_body).chain([declared(Lift::Squat, 1, 50_000), withdrawn()]));

    assert_eq!(squat_order(&attempts), []);
    assert_eq!(total_and_place(&attempts), (None, None));
}

#[test]
fn rejects_declaration_after_withdrawal() {
    let attempts = replay([withdrawn()]);
    let squat = declaration(Lift::Squat, 1, 50_000);

    let violation =
        validate_declaration(&[entry()], &attempts, &rules(FULL_TOTAL), squat).unwrap_err();
    assert_eq!(violation, RuleViolation::AthleteOut);
    assert!(!violation.can_be_forced());
}

#[test]
fn restores_declarations_when_withdrawal_is_undone() {
    let squat = declaration(Lift::Squat, 1, 180_000);
    let undone = EventKind::WithdrawalUndone { entry: ATHLETE };
    let attempts = replay([EventKind::Declared(squat), withdrawn(), undone]);

    assert_eq!(attempts.status(ATHLETE), AthleteStatus::default());
    assert_eq!(attempts.get(squat.attempt).load, Some(squat.load));
    assert_eq!(squat_order(&attempts), [squat.attempt]);

    let heavier = Declaration {
        load: Mass::from_grams(185_000),
        ..squat
    };
    assert_eq!(
        validate_declaration(&[entry()], &attempts, &rules(FULL_TOTAL), heavier),
        Ok(())
    );
}

#[test]
fn withdraws_only_the_named_athlete() {
    let attempts = replay([withdrawn()]);
    assert!(attempts.status(ATHLETE).withdrawn);
    assert!(!attempts.status(EntryId(2)).withdrawn);
}
