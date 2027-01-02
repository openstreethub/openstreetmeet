use std::fs;
use std::path::PathBuf;

use osm_domain::{
    AttemptAction, AttemptId, Bodyweight, Declaration, Entry, EntryId, EventKind, Flight, Judgment,
    Lift, Mass, Meet, Override, PlatformNumber, ShortText,
};
use osm_session::{EntryConflict, MergeError, Session, SessionError};
use tempfile::TempDir;

const FIRST: PlatformNumber = PlatformNumber::new(1).unwrap();
const SECOND: PlatformNumber = PlatformNumber::new(2).unwrap();
const CAMILLE: EntryId = EntryId(1);
const ALEX: EntryId = EntryId(2);

/// Returns the example meet of `osm_domain` without events, with Camille on the
/// first platform and Alex on the second.
fn meet() -> Meet {
    let example: Meet =
        serde_json::from_str(include_str!("../../osm_domain/tests/fixtures/meet.json")).unwrap();
    let camille = example.entries[0].clone();
    let alex = Entry {
        flight: camille.flight.map(|flight| Flight {
            platform: SECOND,
            ..flight
        }),
        ..athlete(&camille, ALEX, "Alex Martin")
    };
    Meet::new(
        example.details.clone(),
        example.initial_rules().clone(),
        vec![camille, alex],
        example.inventory,
    )
}

fn athlete(like: &Entry, id: EntryId, name: &str) -> Entry {
    Entry {
        id,
        name: ShortText::new(name).unwrap(),
        ..like.clone()
    }
}

fn attempt(entry: EntryId) -> AttemptId {
    AttemptId {
        entry,
        lift: Lift::MuscleUp,
        number: 1.try_into().unwrap(),
    }
}

fn declared(entry: EntryId, load: u32) -> EventKind {
    EventKind::Attempt {
        id: attempt(entry),
        action: AttemptAction::Declared(Declaration {
            load: Mass::from_grams(load),
            targets_record: false,
        }),
    }
}

fn good_lift(entry: EntryId) -> EventKind {
    EventKind::Attempt {
        id: attempt(entry),
        action: AttemptAction::Judged {
            judgment: Judgment::GoodLift,
        },
    }
}

fn rules_changed(meet: &Meet) -> EventKind {
    EventKind::RulesChanged {
        rules: Box::new(meet.rules().clone()),
        decision: Override::new("Martin", "Late start").unwrap(),
    }
}

/// Closes a session, then opens its file again.
fn reopen(session: Session) -> Session {
    let path = session.path().to_owned();
    drop(session);
    Session::open(path).unwrap()
}

fn edit_entry(session: &mut Session, id: EntryId, edit: impl FnOnce(&mut Entry)) {
    let mut meet = session.meet().clone();
    edit(
        meet.entries
            .iter_mut()
            .find(|entry| entry.id == id)
            .unwrap(),
    );
    session.save(meet).unwrap();
}

fn weigh(entry: &mut Entry, grams: u32) {
    entry.bodyweight = Some(Bodyweight::new(Mass::from_grams(grams)).unwrap());
}

/// A meet whose file was copied for a second platform.
struct Platforms {
    first: Session,
    second: Session,
    folder: TempDir,
}

impl Platforms {
    fn new() -> Self {
        let folder = TempDir::new().unwrap();
        let mut first = Session::create(folder.path().join("first.json"), FIRST, meet()).unwrap();
        first.record(declared(CAMILLE, 20_000)).unwrap();
        fs::copy(first.path(), folder.path().join("second.json")).unwrap();
        let mut second = Session::open(folder.path().join("second.json")).unwrap();
        second.set_platform(SECOND).unwrap();
        Self {
            first,
            second,
            folder,
        }
    }

    fn files(&self) -> [Vec<u8>; 2] {
        [&self.first, &self.second].map(|session| fs::read(session.path()).unwrap())
    }

    /// Returns why the merge is refused, after checking that no file changed.
    fn refusal(&self) -> MergeError {
        let before = self.files();
        let error = self.first.prepare_merge(self.second.path()).unwrap_err();
        assert_eq!(self.files(), before);
        error
    }

    fn merge(&mut self) {
        let merge = self.first.prepare_merge(self.second.path()).unwrap();
        self.first.apply_merge(merge).unwrap();
    }
}

#[test]
fn merges_the_events_of_two_platforms() {
    let mut platforms = Platforms::new();
    platforms.first.record(good_lift(CAMILLE)).unwrap();
    platforms.second.record(declared(ALEX, 30_000)).unwrap();
    platforms.second.record(good_lift(ALEX)).unwrap();

    platforms.merge();

    let meet = platforms.first.meet().clone();
    let merged = reopen(platforms.first);
    assert_eq!(merged.meet(), &meet);
    assert_eq!(merged.platform(), FIRST);
    let ids: Vec<_> = merged
        .meet()
        .events()
        .iter()
        .map(|event| (event.id.seq, event.id.platform))
        .collect();
    assert_eq!(ids, [(1, FIRST), (2, FIRST), (2, SECOND), (3, SECOND)]);
    for athlete in [CAMILLE, ALEX] {
        let attempts = merged.meet().attempts();
        let judged = attempts.get(attempt(athlete));
        assert_eq!(judged.judgment, Some(Judgment::GoodLift));
    }
}

#[test]
fn merges_the_same_file_twice() {
    let mut platforms = Platforms::new();
    platforms.second.record(declared(ALEX, 30_000)).unwrap();
    platforms.merge();
    let once = platforms.first.meet().clone();
    platforms.merge();
    assert_eq!(platforms.first.meet(), &once);
}

#[test]
fn changes_nothing_before_the_merge_is_applied() {
    let mut platforms = Platforms::new();
    platforms.second.record(declared(ALEX, 30_000)).unwrap();
    let before = platforms.files();
    platforms
        .first
        .prepare_merge(platforms.second.path())
        .unwrap();
    assert_eq!(platforms.files(), before);
}

#[test]
fn keeps_athletes_of_either_file() {
    let mut platforms = Platforms::new();
    for (session, id, name) in [
        (&mut platforms.first, EntryId(3), "Lou Petit"),
        (&mut platforms.second, EntryId(4), "Noa Roux"),
    ] {
        let mut meet = session.meet().clone();
        let late = athlete(&meet.entries[0], id, name);
        meet.entries.push(late);
        session.save(meet).unwrap();
    }

    platforms.merge();

    let ids: Vec<_> = platforms
        .first
        .meet()
        .entries
        .iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(ids, [CAMILLE, ALEX, EntryId(3), EntryId(4)]);
}

#[test]
fn keeps_its_own_details_and_plates() {
    let mut platforms = Platforms::new();
    let mut meet = platforms.second.meet().clone();
    meet.details.name = ShortText::new("Open de Paris").unwrap();
    meet.inventory.plates.clear();
    platforms.second.save(meet).unwrap();
    let before = platforms.first.meet().clone();

    platforms.merge();

    assert_eq!(platforms.first.meet(), &before);
}

#[test]
fn recovers_events_lost_by_restoring_a_backup() {
    let mut platforms = Platforms::new();
    platforms.first.record(good_lift(CAMILLE)).unwrap();
    let complete = platforms.first.meet().clone();
    let first = platforms.first.path().to_owned();
    let merge = platforms.second.prepare_merge(&first).unwrap();
    platforms.second.apply_merge(merge).unwrap();

    drop(platforms.first);
    platforms.first = Session::restore(&Session::backups(&first).unwrap()[0]).unwrap();
    assert_ne!(platforms.first.meet(), &complete);
    platforms.merge();

    assert_eq!(platforms.first.meet(), &complete);
}

#[test]
fn refuses_events_recorded_after_restoring_a_backup() {
    let mut platforms = Platforms::new();
    platforms.first.record(good_lift(CAMILLE)).unwrap();
    let first = platforms.first.path().to_owned();
    let merge = platforms.second.prepare_merge(&first).unwrap();
    platforms.second.apply_merge(merge).unwrap();

    drop(platforms.first);
    platforms.first = Session::restore(&Session::backups(&first).unwrap()[0]).unwrap();
    platforms.first.record(declared(CAMILLE, 25_000)).unwrap();

    assert!(matches!(
        platforms.refusal(),
        MergeError::ConflictingEvents(FIRST)
    ));
}

#[test]
fn refuses_another_meet() {
    let platforms = Platforms::new();
    let path = platforms.folder.path().join("other.json");
    Session::create(&path, SECOND, meet()).unwrap();
    let result = platforms.first.prepare_merge(path);
    assert!(matches!(result, Err(MergeError::OtherMeet)));
}

#[test]
fn refuses_two_files_of_the_same_platform() {
    let mut platforms = Platforms::new();
    platforms.second.set_platform(FIRST).unwrap();
    assert_eq!(
        platforms.refusal().to_string(),
        "both files are set up as platform 1"
    );
}

#[test]
fn refuses_an_athlete_recorded_in_both_files() {
    let mut platforms = Platforms::new();
    platforms.first.record(good_lift(CAMILLE)).unwrap();
    platforms.second.record(good_lift(CAMILLE)).unwrap();
    assert_eq!(
        platforms.refusal().to_string(),
        "both files have new events for Camille Dupont"
    );
}

#[test]
fn refuses_different_starting_rules() {
    let mut platforms = Platforms::new();
    let mut meet = platforms.second.meet().clone();
    let mut rules = meet.rules().clone();
    rules.appeals_per_athlete += 1;
    meet.set_rules(rules).unwrap();
    platforms.second.save(meet).unwrap();
    assert!(matches!(platforms.refusal(), MergeError::DifferentRules));
}

#[test]
fn refuses_rules_changed_in_both_files() {
    let mut platforms = Platforms::new();
    platforms.first.record(rules_changed(&meet())).unwrap();
    platforms.merge();
    platforms.second.record(rules_changed(&meet())).unwrap();
    assert!(matches!(
        platforms.refusal(),
        MergeError::RulesChangedInBoth
    ));
}

#[test]
fn keeps_the_entry_of_the_platform_the_athlete_lifts_on() {
    let mut platforms = Platforms::new();
    edit_entry(&mut platforms.first, CAMILLE, |entry| weigh(entry, 62_000));
    edit_entry(&mut platforms.first, ALEX, |entry| weigh(entry, 74_200));
    edit_entry(&mut platforms.second, ALEX, |entry| weigh(entry, 72_400));
    let [camille, alex] = [&platforms.first, &platforms.second].map(|s| s.meet().entries.clone());
    let expected = vec![camille[0].clone(), alex[1].clone()];

    let merge = platforms
        .first
        .prepare_merge(platforms.second.path())
        .unwrap();
    assert_eq!(
        merge.conflicts(),
        [
            EntryConflict {
                kept: camille[0].clone(),
                discarded: alex[0].clone(),
            },
            EntryConflict {
                kept: alex[1].clone(),
                discarded: camille[1].clone(),
            },
        ]
    );
    platforms.first.apply_merge(merge).unwrap();

    assert_eq!(reopen(platforms.first).meet().entries, expected);
}

#[test]
fn keeps_a_bodyweight_recorded_in_one_file() {
    let flights: [fn(Flight) -> Option<Flight>; 2] = [Some, |_| None];
    for flight in flights {
        for weighed_in_first in [true, false] {
            let mut platforms = Platforms::new();
            for (session, weighed) in [
                (&mut platforms.first, weighed_in_first),
                (&mut platforms.second, !weighed_in_first),
            ] {
                edit_entry(session, ALEX, |entry| {
                    entry.flight = entry.flight.and_then(flight);
                    entry.bodyweight = None;
                    if weighed {
                        weigh(entry, 72_400);
                    }
                });
            }

            let merge = platforms
                .first
                .prepare_merge(platforms.second.path())
                .unwrap();
            assert_eq!(merge.conflicts(), []);
            platforms.first.apply_merge(merge).unwrap();

            let bodyweight = platforms.first.meet().entries[1].bodyweight.unwrap();
            assert_eq!(bodyweight.get(), Mass::from_grams(72_400));
        }
    }
}

#[test]
fn lists_no_conflict_between_identical_entries() {
    let platforms = Platforms::new();
    let merge = platforms
        .first
        .prepare_merge(platforms.second.path())
        .unwrap();
    assert_eq!(merge.conflicts(), []);
}

#[test]
fn accepts_a_corrected_name_or_date_of_birth() {
    let corrections: [fn(&mut Entry); 2] = [
        |entry| entry.name = ShortText::new("Alexe Martin").unwrap(),
        |entry| entry.date_of_birth = entry.date_of_birth.succ_opt().unwrap(),
    ];
    for correct in corrections {
        let mut platforms = Platforms::new();
        edit_entry(&mut platforms.second, ALEX, correct);
        platforms.merge();
        assert_eq!(platforms.first.meet(), platforms.second.meet());
    }
}

#[test]
fn refuses_one_entry_for_two_athletes() {
    let mut platforms = Platforms::new();
    edit_entry(&mut platforms.second, ALEX, |entry| {
        entry.name = ShortText::new("Noa Roux").unwrap();
        entry.date_of_birth = entry.date_of_birth.succ_opt().unwrap();
    });
    assert_eq!(
        platforms.refusal().to_string(),
        "the files use the same entry for Alex Martin and Noa Roux"
    );
}

#[test]
fn refuses_an_athlete_moved_to_another_platform_in_one_file() {
    let moves: [fn(&mut Entry); 2] = [
        |entry| entry.flight.as_mut().unwrap().platform = FIRST,
        |entry| entry.flight = None,
    ];
    for change in moves {
        let mut platforms = Platforms::new();
        edit_entry(&mut platforms.second, ALEX, change);
        assert_eq!(
            platforms.refusal().to_string(),
            "the files disagree on the platform of Alex Martin"
        );
    }
}

#[test]
fn refuses_different_data_for_an_athlete_of_neither_platform() {
    for flight_platform in [None, PlatformNumber::new(3)] {
        let mut platforms = Platforms::new();
        for (session, grams) in [
            (&mut platforms.first, 74_200),
            (&mut platforms.second, 72_400),
        ] {
            edit_entry(session, ALEX, |entry| {
                weigh(entry, grams);
                entry.flight = flight_platform.map(|platform| Flight {
                    platform,
                    ..entry.flight.unwrap()
                });
            });
        }
        assert!(matches!(platforms.refusal(), MergeError::OtherPlatform(_)));
    }
}

#[test]
fn continues_an_attempt_declared_on_the_other_platform() {
    let mut platforms = Platforms::new();
    platforms.second.record(declared(CAMILLE, 40_000)).unwrap();
    platforms.merge();
    platforms.first.record(declared(CAMILLE, 45_000)).unwrap();
    platforms.first.record(good_lift(CAMILLE)).unwrap();

    let attempts = platforms.first.meet().attempts();
    assert_eq!(
        attempts.best_lift(CAMILLE, Lift::MuscleUp),
        Some(Mass::from_grams(45_000))
    );
}

#[test]
fn refuses_a_merge_prepared_before_a_change() {
    let mut platforms = Platforms::new();
    platforms.second.record(declared(ALEX, 30_000)).unwrap();
    let merge = platforms
        .first
        .prepare_merge(platforms.second.path())
        .unwrap();
    platforms.first.record(good_lift(CAMILLE)).unwrap();
    let before = platforms.first.meet().clone();

    let result = platforms.first.apply_merge(merge);

    assert!(matches!(result, Err(MergeError::MeetChanged)));
    assert_eq!(platforms.first.meet(), &before);
}

#[test]
fn refuses_a_damaged_file() {
    let platforms = Platforms::new();
    let path: PathBuf = platforms.folder.path().join("damaged.json");
    fs::write(&path, "damaged").unwrap();
    let result = platforms.first.prepare_merge(path);
    assert!(matches!(
        result,
        Err(MergeError::File(SessionError::Invalid(_)))
    ));
}
