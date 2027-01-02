mod common;

use std::num::NonZeroU8;

use chrono::NaiveDate;
use common::rules;
use osm_domain::{
    AthleteAction, AthleteStatus, AttemptAction, AttemptId, AttemptTable, Bodyweight, Declaration,
    Entry, EntryId, Event, EventId, EventKind, Flight, Judgment, Lift, Mass, NonZeroMass, Override,
    PlatformNumber, RankingFormula, RisEdition, RuleViolation, Rules, Sex, ShortText, WeightClass,
    class_places, cross_class_places, lifting_order, proposed_load, validate_declaration,
};

const ATHLETE: EntryId = EntryId(1);
const RIVAL: EntryId = EntryId(2);
const FULL_TOTAL: [Lift; 4] = [Lift::MuscleUp, Lift::Pull, Lift::Dip, Lift::Squat];
const FLIGHT: Flight = Flight {
    day: NonZeroU8::MIN,
    platform: PlatformNumber::new(1).unwrap(),
    letter: 'A',
};

fn entry() -> Entry {
    Entry {
        id: ATHLETE,
        name: ShortText::new("Alves").unwrap(),
        sex: Sex::M,
        weight_class: WeightClass::UpTo(NonZeroMass::from_grams(73_000).unwrap()),
        date_of_birth: NaiveDate::default(),
        division: ShortText::new("Open").unwrap(),
        guest: false,
        bodyweight: Some(Bodyweight::new(Mass::from_grams(70_000)).unwrap()),
        flight: Some(FLIGHT),
    }
}

const fn attempt(lift: Lift, number: u8) -> AttemptId {
    AttemptId {
        entry: ATHLETE,
        lift,
        number: NonZeroU8::new(number).unwrap(),
    }
}

const fn declaration(grams: u32) -> Declaration {
    Declaration {
        load: Mass::from_grams(grams),
        targets_record: false,
    }
}

const fn declared(lift: Lift, number: u8, grams: u32) -> EventKind {
    EventKind::Attempt {
        id: attempt(lift, number),
        action: AttemptAction::Declared(declaration(grams)),
    }
}

/// Returns a good first attempt in each lift.
fn good_lifts(entry: EntryId, lifts: &[Lift], grams: u32) -> impl Iterator<Item = EventKind> {
    lifts.iter().flat_map(move |&lift| {
        let id = AttemptId {
            entry,
            ..attempt(lift, 1)
        };
        [
            EventKind::Attempt {
                id,
                action: AttemptAction::Declared(declaration(grams)),
            },
            EventKind::Attempt {
                id,
                action: AttemptAction::Judged {
                    judgment: Judgment::GoodLift,
                },
            },
        ]
    })
}

fn withdrawn() -> EventKind {
    EventKind::Athlete {
        entry: ATHLETE,
        action: AthleteAction::Withdrawn {
            reason: Some("Shoulder injury".to_owned()),
        },
    }
}

fn decision() -> Override {
    Override::new("Martin", "Insulted a referee").unwrap()
}

fn disqualified() -> EventKind {
    EventKind::Athlete {
        entry: ATHLETE,
        action: AthleteAction::Disqualified {
            decision: decision(),
        },
    }
}

fn disqualification_reversed() -> EventKind {
    EventKind::Athlete {
        entry: ATHLETE,
        action: AthleteAction::DisqualificationReversed {
            decision: decision(),
        },
    }
}

fn replay(kinds: impl IntoIterator<Item = EventKind>) -> AttemptTable {
    let events: Vec<_> = (1..)
        .zip(kinds)
        .map(|(seq, kind)| Event {
            id: EventId {
                platform: PlatformNumber::new(1).unwrap(),
                seq,
            },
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
    let attempts = replay(good_lifts(ATHLETE, &FULL_TOTAL, 50_000).chain([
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
    let attempts = replay(
        good_lifts(ATHLETE, &upper_body, 50_000)
            .chain([declared(Lift::Squat, 1, 50_000), withdrawn()]),
    );

    assert_eq!(squat_order(&attempts), []);
    assert_eq!(total_and_place(&attempts), (None, None));
}

fn validate_squat(attempts: &AttemptTable, grams: u32) -> Result<(), RuleViolation> {
    validate_declaration(
        &[entry()],
        attempts,
        &rules(FULL_TOTAL),
        attempt(Lift::Squat, 1),
        declaration(grams),
    )
}

#[test]
fn rejects_declaration_after_withdrawal() {
    let attempts = replay([withdrawn()]);
    let violation = validate_squat(&attempts, 50_000).unwrap_err();
    assert_eq!(violation, RuleViolation::AthleteOut);
    assert!(!violation.can_be_forced());
}

#[test]
fn restores_declarations_when_withdrawal_is_reversed() {
    let squat = attempt(Lift::Squat, 1);
    let reversed = EventKind::Athlete {
        entry: ATHLETE,
        action: AthleteAction::WithdrawalReversed,
    };
    let attempts = replay([declared(Lift::Squat, 1, 180_000), withdrawn(), reversed]);

    assert_eq!(attempts.status(ATHLETE), AthleteStatus::default());
    assert_eq!(attempts.get(squat).load, Some(Mass::from_grams(180_000)));
    assert_eq!(squat_order(&attempts), [squat]);
    assert_eq!(validate_squat(&attempts, 185_000), Ok(()));
}

#[test]
fn withdraws_only_the_named_athlete() {
    let attempts = replay([withdrawn()]);
    assert!(attempts.status(ATHLETE).withdrawn);
    assert!(!attempts.status(EntryId(2)).withdrawn);
}

/// Replays a meet the athlete leads with 200 kg, ahead of the rival with 180 kg.
fn replay_led_meet(kinds: impl IntoIterator<Item = EventKind>) -> AttemptTable {
    let lifts =
        good_lifts(ATHLETE, &FULL_TOTAL, 50_000).chain(good_lifts(RIVAL, &FULL_TOTAL, 45_000));
    replay(lifts.chain(kinds))
}

/// Returns the places of the athlete and the rival, in their class then by RIS.
fn places(attempts: &AttemptTable) -> [[Option<usize>; 2]; 2] {
    let entries = [
        entry(),
        Entry {
            id: RIVAL,
            name: ShortText::new("Bauer").unwrap(),
            ..entry()
        },
    ];
    let rules = Rules {
        ranking_formula: RankingFormula::Ris(RisEdition::V2026),
        ..rules(FULL_TOTAL)
    };
    [
        class_places(&entries, attempts, &rules),
        cross_class_places(&entries, attempts, &rules),
    ]
    .map(|places| [ATHLETE, RIVAL].map(|id| places.get(&id).copied()))
}

#[test]
fn gives_first_place_to_next_athlete_after_disqualification() {
    assert_eq!(places(&replay_led_meet([])), [[Some(1), Some(2)]; 2]);

    let attempts = replay_led_meet([disqualified()]);
    assert_eq!(places(&attempts), [[None, Some(1)]; 2]);
}

#[test]
fn keeps_attempts_but_no_total_after_disqualification() {
    let attempts = replay_led_meet([disqualified()]);

    let squat = attempts.get(attempt(Lift::Squat, 1));
    assert_eq!(squat.load, Some(Mass::from_grams(50_000)));
    assert_eq!(squat.judgment, Some(Judgment::GoodLift));
    assert_eq!(
        attempts.best_lift(ATHLETE, Lift::Squat),
        Some(Mass::from_grams(50_000))
    );
    assert_eq!(attempts.total(ATHLETE, &rules(FULL_TOTAL).format), None);
}

#[test]
fn restores_total_and_place_when_disqualification_is_reversed() {
    let attempts = replay_led_meet([disqualified(), disqualification_reversed()]);

    assert_eq!(places(&attempts), [[Some(1), Some(2)]; 2]);
    assert_eq!(
        attempts.total(ATHLETE, &rules(FULL_TOTAL).format),
        Some(Mass::from_grams(200_000))
    );
}

#[test]
fn takes_disqualified_athlete_out_of_lifting_order() {
    let attempts = replay([declared(Lift::Squat, 1, 180_000), disqualified()]);

    assert_eq!(squat_order(&attempts), []);
    assert_eq!(
        validate_squat(&attempts, 180_000),
        Err(RuleViolation::AthleteOut)
    );
}

#[test]
fn proposes_nothing_when_athlete_is_out() {
    let second_dip = attempt(Lift::Dip, 2);
    let proposed_after = |kinds: &[EventKind]| {
        let lifts = good_lifts(ATHLETE, &[Lift::Dip], 50_000);
        let attempts = replay(lifts.chain(kinds.iter().cloned()));
        proposed_load(&attempts, &rules(FULL_TOTAL), second_dip)
    };

    assert_eq!(proposed_after(&[]), Some(Mass::from_grams(51_250)));
    assert_eq!(proposed_after(&[withdrawn()]), None);
    assert_eq!(proposed_after(&[disqualified()]), None);
}

#[test]
fn reverses_withdrawal_and_disqualification_separately() {
    let reversed = EventKind::Athlete {
        entry: ATHLETE,
        action: AthleteAction::WithdrawalReversed,
    };
    let out = [withdrawn(), disqualified()];

    let still_disqualified = replay(out.clone().into_iter().chain([reversed]));
    assert_eq!(
        still_disqualified.status(ATHLETE),
        AthleteStatus {
            withdrawn: false,
            disqualified: true,
        }
    );

    let still_withdrawn = replay(out.into_iter().chain([disqualification_reversed()]));
    assert_eq!(
        still_withdrawn.status(ATHLETE),
        AthleteStatus {
            withdrawn: true,
            disqualified: false,
        }
    );
}
