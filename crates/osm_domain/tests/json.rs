//! The JSON of a meet, as written to the competition file.
//!
//! `fixtures/meet.json` has one event of each kind. Add an event there when you
//! add an [`EventKind`].

use std::collections::HashMap;
use std::num::NonZeroU8;

use chrono::NaiveDate;
use osm_domain::{
    AgeRange, AthleteAction, AttemptAction, AttemptId, Bodyweight, Color, Declaration, Division,
    Divisions, Entry, EntryId, Event, EventId, EventKind, Flight, Format, Judgment, Lift, Mass,
    Meet, MeetDays, MeetDetails, NonZeroMass, OrderTieBreak, Override, Plate, PlateStock,
    PlatformNumber, RankTieBreak, RankingFormula, RisEdition, Rules, Sex, ShortText, WeightClass,
    WeightClasses,
};
use serde_json::{Value, json};

#[expect(dead_code)]
mod common;

const FIXTURE: &str = include_str!("fixtures/meet.json");

fn text(text: &str) -> ShortText {
    ShortText::new(text).unwrap()
}

fn details() -> MeetDetails {
    let [first, last] = [15, 16].map(|day| NaiveDate::from_ymd_opt(2027, 5, day).unwrap());
    MeetDetails {
        name: text("Open de Lyon"),
        days: MeetDays::new(first, last).unwrap(),
        city: Some(text("Lyon")),
        country: Some(text("France")),
        federation: None,
    }
}

fn entry() -> Entry {
    Entry {
        id: EntryId(1),
        name: text("Camille Dupont"),
        sex: Sex::F,
        date_of_birth: NaiveDate::from_ymd_opt(1998, 4, 23).unwrap(),
        weight_class: WeightClass::UpTo(NonZeroMass::from_grams(63_000).unwrap()),
        division: text("Open"),
        guest: false,
        bodyweight: Some(Bodyweight::new(Mass::from_grams(62_450)).unwrap()),
        flight: Some(Flight {
            day: NonZeroU8::MIN,
            platform: PlatformNumber::new(1).unwrap(),
            letter: 'A',
        }),
    }
}

fn rules() -> Rules {
    let mut rules = common::rules([Lift::MuscleUp, Lift::Squat]);
    rules.lifts.squat.change_limits = HashMap::from([(NonZeroU8::new(3).unwrap(), 2)]);
    rules.divisions = Divisions::new([
        Division {
            name: text("Open"),
            age: None,
        },
        Division {
            name: text("Master"),
            age: Some(AgeRange::new(40, None).unwrap()),
        },
    ])
    .unwrap();
    rules.no_lift_reasons = HashMap::from([(Lift::Squat, vec!["Depth".to_owned()])]);
    rules.lifting_order_tie_breaks = vec![OrderTieBreak::PreviousOrder, OrderTieBreak::Bodyweight];
    rules.ranking_tie_breaks = vec![RankTieBreak::Bodyweight, RankTieBreak::FirstToReachTotal];
    rules
}

fn every_kind_of_event() -> Vec<EventKind> {
    let entry = EntryId(1);
    let attempt = AttemptId {
        entry,
        lift: Lift::MuscleUp,
        number: NonZeroU8::MIN,
    };
    let declaration = Declaration {
        load: Mass::from_grams(21_250),
        targets_record: false,
    };
    let no_lift = Judgment::NoLift {
        reason: Some("Elbows not locked".to_owned()),
    };
    let decision = Override::new("Martin", "Wrong load on the belt").unwrap();

    vec![
        EventKind::Attempt {
            id: attempt,
            action: AttemptAction::Declared(declaration),
        },
        EventKind::Attempt {
            id: attempt,
            action: AttemptAction::DeclarationForced {
                declaration,
                decision: decision.clone(),
            },
        },
        EventKind::Attempt {
            id: attempt,
            action: AttemptAction::LoadCorrected {
                load: Mass::from_grams(22_500),
            },
        },
        EventKind::Attempt {
            id: attempt,
            action: AttemptAction::Skipped,
        },
        EventKind::Attempt {
            id: attempt,
            action: AttemptAction::Judged {
                judgment: no_lift.clone(),
            },
        },
        EventKind::Attempt {
            id: attempt,
            action: AttemptAction::JudgmentCorrected {
                judgment: Judgment::GoodLift,
            },
        },
        EventKind::Attempt {
            id: attempt,
            action: AttemptAction::RetakeGranted {
                decision: decision.clone(),
            },
        },
        EventKind::Attempt {
            id: attempt,
            action: AttemptAction::Appealed { granted: true },
        },
        EventKind::Attempt {
            id: attempt,
            action: AttemptAction::JudgmentOverridden {
                judgment: no_lift,
                decision: decision.clone(),
            },
        },
        EventKind::Athlete {
            entry,
            action: AthleteAction::Withdrawn {
                reason: Some("Shoulder injury".to_owned()),
            },
        },
        EventKind::Athlete {
            entry,
            action: AthleteAction::WithdrawalReversed,
        },
        EventKind::Athlete {
            entry,
            action: AthleteAction::Disqualified {
                decision: decision.clone(),
            },
        },
        EventKind::Athlete {
            entry,
            action: AthleteAction::DisqualificationReversed {
                decision: decision.clone(),
            },
        },
        EventKind::RulesChanged {
            rules: Box::new(Rules {
                ranking_formula: RankingFormula::Ris(RisEdition::V2026),
                ..rules()
            }),
            decision,
        },
    ]
}

fn meet() -> Meet {
    let mut inventory = common::inventory();
    inventory.plates.push(PlateStock {
        plate: Plate {
            weight: NonZeroMass::from_grams(20_000).unwrap(),
            color: Color {
                red: 0,
                green: 90,
                blue: 200,
            },
        },
        count: 8,
    });
    let mut meet = Meet::new(details(), rules(), vec![entry()], inventory);
    for (seq, kind) in (1..).zip(every_kind_of_event()) {
        meet.record(Event {
            id: EventId {
                seq,
                platform: PlatformNumber::new(1).unwrap(),
            },
            timestamp_ms: 1_809_160_200_000,
            kind,
        });
    }
    meet
}

#[test]
fn writes_a_meet_as_in_the_example_file() {
    let expected: Value = serde_json::from_str(FIXTURE).unwrap();
    assert_eq!(serde_json::to_value(meet()).unwrap(), expected);
}

#[test]
fn reads_the_example_file() {
    assert_eq!(serde_json::from_str::<Meet>(FIXTURE).unwrap(), meet());
}

#[test]
fn refuses_a_decision_without_a_reason() {
    let error = serde_json::from_value::<Override>(json!({ "official": "Martin", "reason": " " }));
    assert!(error.is_err());
}

#[test]
fn refuses_a_meet_that_ends_before_it_starts() {
    let mut details = serde_json::to_value(details()).unwrap();
    details["days"]["last"] = json!("2027-05-14");
    assert!(serde_json::from_value::<MeetDetails>(details).is_err());
}

#[test]
fn refuses_a_blank_city() {
    let mut details = serde_json::to_value(details()).unwrap();
    details["city"] = json!(" ");
    assert!(serde_json::from_value::<MeetDetails>(details).is_err());
}

#[test]
fn refuses_a_maximum_age_below_the_minimum() {
    let range = json!({ "min": 35, "max": 18 });
    assert!(serde_json::from_value::<AgeRange>(range).is_err());
}

#[test]
fn refuses_a_negative_mass() {
    assert!(serde_json::from_value::<Mass>(json!(-20_000)).is_err());
}

#[test]
fn refuses_a_plate_without_weight() {
    let color = json!({ "red": 0, "green": 90, "blue": 200 });
    let plate = json!({ "weight": 0, "color": color });
    assert!(serde_json::from_value::<Plate>(plate).is_err());
}

#[test]
fn refuses_an_unlikely_bodyweight() {
    assert!(serde_json::from_value::<Bodyweight>(json!(7_240)).is_err());
}

#[test]
fn refuses_rules_without_a_division() {
    assert!(serde_json::from_value::<Divisions>(json!([])).is_err());
}

#[test]
fn refuses_a_format_without_lifts() {
    assert!(serde_json::from_value::<Format>(json!([])).is_err());
}

#[test]
fn refuses_a_platform_number_of_zero() {
    let id = json!({ "seq": 1, "platform": 0 });
    assert!(serde_json::from_value::<EventId>(id).is_err());
}

#[test]
fn refuses_an_attempt_number_of_zero() {
    let attempt = json!({ "entry": 1, "lift": "squat", "number": 0 });
    assert!(serde_json::from_value::<AttemptId>(attempt).is_err());
}

#[test]
fn sorts_lifts_and_weight_classes_edited_by_hand() {
    let format: Format = serde_json::from_value(json!(["squat", "pull", "squat"])).unwrap();
    assert_eq!(format.lifts(), [Lift::Pull, Lift::Squat]);

    let classes: WeightClasses = serde_json::from_value(json!([73_000, 66_000])).unwrap();
    assert_eq!(
        classes,
        WeightClasses::new([66_000, 73_000].map(|grams| NonZeroMass::from_grams(grams).unwrap()))
    );
}

#[test]
fn refuses_unknown_fields_everywhere() {
    let example: Value = serde_json::from_str(FIXTURE).unwrap();
    for path in object_paths(&example, "") {
        let mut edited = example.clone();
        edited.pointer_mut(&path).unwrap()["added_later"] = Value::Null;
        assert!(serde_json::from_value::<Meet>(edited).is_err(), "{path}");
    }
}

fn object_paths(value: &Value, path: &str) -> Vec<String> {
    match value {
        Value::Object(fields) => std::iter::once(path.to_owned())
            .chain(
                fields
                    .iter()
                    .flat_map(|(name, field)| object_paths(field, &format!("{path}/{name}"))),
            )
            .collect(),
        Value::Array(items) => (0..)
            .zip(items)
            .flat_map(|(index, item)| object_paths(item, &format!("{path}/{index}")))
            .collect(),
        _ => Vec::new(),
    }
}
