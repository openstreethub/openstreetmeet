use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use osm_domain::{EntryAction, EntryId, EventId, EventKind, Meet, PlatformNumber, ShortText};
use osm_session::{Backup, MeetId, Session, SessionError};
use serde_json::{Value, json};
use tempfile::TempDir;

const PLATFORM: PlatformNumber = PlatformNumber::new(2).unwrap();

const WITHDRAWAL: EventKind = EventKind::Entry {
    id: EntryId(1),
    action: EntryAction::Withdrawn { reason: None },
};

fn now_ms() -> i64 {
    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    since_epoch.as_millis().try_into().unwrap()
}

/// Returns the example meet of `osm_domain`, with one event of each kind.
fn meet() -> Meet {
    serde_json::from_str(include_str!("../../osm_domain/tests/fixtures/meet.json")).unwrap()
}

fn renamed(name: &str) -> Meet {
    let mut meet = meet();
    meet.details.name = ShortText::new(name).unwrap();
    meet
}

fn meet_path(folder: &TempDir) -> PathBuf {
    folder.path().join("lyon.json")
}

/// Closes a session, then opens its file again.
fn reopen(session: Session) -> Session {
    let path = session.path().to_owned();
    drop(session);
    Session::open(path).unwrap()
}

/// Creates a competition file, then edits its JSON.
fn edited_file(path: &Path, edit: impl FnOnce(&mut Value)) -> Vec<u8> {
    Session::create(path, PLATFORM, meet()).unwrap();
    let mut json = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    edit(&mut json);
    let bytes = serde_json::to_vec(&json).unwrap();
    fs::write(path, &bytes).unwrap();
    bytes
}

#[test]
fn opens_the_meet_it_created() {
    let folder = TempDir::new().unwrap();
    let created = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    let meet_id = created.meet_id();
    let opened = reopen(created);

    assert_eq!(opened.meet(), &meet());
    assert_eq!(opened.meet_id(), meet_id);
    assert_eq!(opened.platform(), PLATFORM);
}

#[test]
fn writes_the_versions_next_to_the_meet() {
    let folder = TempDir::new().unwrap();
    let session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();

    let json: Value = serde_json::from_slice(&fs::read(meet_path(&folder)).unwrap()).unwrap();
    assert_eq!(
        json,
        json!({
            "schema_version": 1,
            "app_version": env!("CARGO_PKG_VERSION"),
            "meet_id": session.meet_id().to_string(),
            "platform": 2,
            "meet": meet(),
        })
    );
}

#[test]
fn gives_each_meet_its_own_id() {
    let folder = TempDir::new().unwrap();
    let [first, second] = ["lyon.json", "paris.json"]
        .map(|name| Session::create(folder.path().join(name), PLATFORM, meet()).unwrap());
    assert_ne!(first.meet_id(), second.meet_id());
}

#[test]
fn refuses_to_create_over_an_existing_file() {
    let folder = TempDir::new().unwrap();
    fs::write(meet_path(&folder), "something else").unwrap();

    let result = Session::create(meet_path(&folder), PLATFORM, meet());

    assert!(matches!(result, Err(SessionError::AlreadyExists)));
    assert_eq!(fs::read(meet_path(&folder)).unwrap(), b"something else");
}

#[test]
fn saves_changes_to_the_file() {
    let folder = TempDir::new().unwrap();
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    session.save(renamed("Open de Paris")).unwrap();

    assert_eq!(session.meet(), &renamed("Open de Paris"));
    let meet_id = session.meet_id();
    let opened = reopen(session);
    assert_eq!(opened.meet(), &renamed("Open de Paris"));
    assert_eq!(opened.meet_id(), meet_id);
    assert!(!folder.path().join("lyon.json.tmp").exists());
}

#[test]
fn keeps_the_last_saved_meet_when_saving_fails() {
    let folder = TempDir::new().unwrap();
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    fs::create_dir(folder.path().join("lyon.json.tmp")).unwrap();

    let result = session.save(renamed("Open de Paris"));

    assert!(matches!(result, Err(SessionError::Io(_))));
    assert_eq!(session.meet(), &meet());
    assert_eq!(reopen(session).meet(), &meet());
}

#[test]
fn records_events_with_the_platform_of_the_session() {
    let folder = TempDir::new().unwrap();
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    let last = meet().events().last().unwrap().id;

    let before = now_ms();
    session.record(WITHDRAWAL).unwrap();
    session.record(WITHDRAWAL).unwrap();
    let after = now_ms();

    let opened = reopen(session);
    let recorded = &opened.meet().events()[meet().events().len()..];
    assert_eq!(
        recorded.iter().map(|event| event.id).collect::<Vec<_>>(),
        [1, 2].map(|next| EventId {
            seq: last.seq + next,
            platform: PLATFORM,
        })
    );
    for event in recorded {
        assert_eq!(event.kind, WITHDRAWAL);
        assert!((before..=after).contains(&event.timestamp_ms));
    }
}

#[test]
fn changes_the_platform_of_a_copied_file() {
    let folder = TempDir::new().unwrap();
    let first = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    let copy = folder.path().join("copy.json");
    fs::copy(meet_path(&folder), &copy).unwrap();
    let other_platform = PlatformNumber::new(3).unwrap();

    let mut second = Session::open(&copy).unwrap();
    second.set_platform(other_platform).unwrap();
    assert_eq!(second.meet(), first.meet());
    second.record(WITHDRAWAL).unwrap();

    let opened = reopen(second);
    assert_eq!(opened.platform(), other_platform);
    assert_eq!(opened.meet_id(), first.meet_id());
    let (last, earlier) = opened.meet().events().split_last().unwrap();
    assert_eq!(last.id.platform, other_platform);
    assert_eq!(earlier, first.meet().events());
}

#[test]
fn keeps_the_platform_when_saving_fails() {
    let folder = TempDir::new().unwrap();
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    fs::create_dir(folder.path().join("lyon.json.tmp")).unwrap();

    let result = session.set_platform(PlatformNumber::new(3).unwrap());

    assert!(matches!(result, Err(SessionError::Io(_))));
    assert_eq!(session.platform(), PLATFORM);
}

#[test]
fn forgets_an_event_it_cannot_save() {
    let folder = TempDir::new().unwrap();
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    fs::create_dir(folder.path().join("lyon.json.tmp")).unwrap();

    assert!(matches!(
        session.record(WITHDRAWAL),
        Err(SessionError::Io(_))
    ));
    assert_eq!(session.meet(), &meet());
}

#[test]
fn backs_up_the_file_when_it_saves() {
    let folder = TempDir::new().unwrap();
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    assert!(!folder.path().join("lyon.backups").exists());

    session.save(renamed("Open de Paris")).unwrap();
    session.record(WITHDRAWAL).unwrap();

    assert!(session.backup_error().is_none());
    let backups = fs::read_dir(folder.path().join("lyon.backups")).unwrap();
    assert_eq!(backups.count(), 1);
}

#[test]
fn keeps_the_event_when_the_backup_fails() {
    let folder = TempDir::new().unwrap();
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    let backups = folder.path().join("lyon.backups");
    fs::write(&backups, "not a folder").unwrap();

    session.record(WITHDRAWAL).unwrap();
    assert!(session.backup_error().is_some());
    let recorded = session.meet().clone();
    let mut session = reopen(session);
    assert_eq!(session.meet(), &recorded);

    fs::remove_file(&backups).unwrap();
    session.record(WITHDRAWAL).unwrap();
    assert!(session.backup_error().is_none());
}

/// Returns the copies in a second folder, from all of its subfolders, oldest first.
fn copies(folder: &Path) -> Vec<PathBuf> {
    let mut copies: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .flat_map(|subfolder| fs::read_dir(subfolder.unwrap().path()).unwrap())
        .map(|copy| copy.unwrap().path())
        .filter(|copy| {
            copy.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    copies.sort_unstable();
    copies
}

fn wait_until(mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !condition() {
        assert!(Instant::now() < deadline, "the condition never became true");
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn copies_each_backup_to_the_second_folder() {
    let folder = TempDir::new().unwrap();
    let usb_stick = TempDir::new().unwrap();
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    session.set_second_folder(Some(usb_stick.path().to_owned()));

    session.record(WITHDRAWAL).unwrap();
    let backed_up = session.meet().clone();
    wait_until(|| copies(usb_stick.path()).len() == 1);

    let copy = Session::open(&copies(usb_stick.path())[0]).unwrap();
    assert_eq!(copy.meet(), &backed_up);
    assert!(session.second_folder_error().is_none());
}

#[test]
fn keeps_recording_when_the_usb_stick_is_unplugged() {
    let folder = TempDir::new().unwrap();
    let usb_stick = folder.path().join("usb-stick");
    fs::create_dir(&usb_stick).unwrap();
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    session.set_second_folder(Some(usb_stick.clone()));
    session.record(WITHDRAWAL).unwrap();
    session.copy_to_second_folder().unwrap();

    fs::remove_dir_all(&usb_stick).unwrap();
    // Without its backups, the session makes one at the next save.
    fs::remove_dir_all(folder.path().join("lyon.backups")).unwrap();
    session.record(WITHDRAWAL).unwrap();
    wait_until(|| session.second_folder_error().is_some());

    let error = session.second_folder_error().unwrap();
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert!(session.backup_error().is_none());
    assert!(!usb_stick.exists());
    session.record(WITHDRAWAL).unwrap();

    fs::create_dir(&usb_stick).unwrap();
    session.copy_to_second_folder().unwrap();
    assert!(session.second_folder_error().is_none());
    let recorded = session.meet().clone();
    assert_eq!(reopen(session).meet(), &recorded);
}

#[test]
fn opens_the_copy_after_the_computer_is_lost() {
    let computer = TempDir::new().unwrap();
    let usb_stick = TempDir::new().unwrap();
    let mut session = Session::create(meet_path(&computer), PLATFORM, meet()).unwrap();
    session.set_second_folder(Some(usb_stick.path().to_owned()));
    session.record(WITHDRAWAL).unwrap();
    session.record(WITHDRAWAL).unwrap();
    let recorded = session.meet().clone();

    session.copy_to_second_folder().unwrap();
    drop(session);
    computer.close().unwrap();

    let copies = copies(usb_stick.path());
    let newest = Session::open(copies.last().unwrap()).unwrap();
    assert_eq!(newest.meet(), &recorded);
}

#[test]
fn keeps_the_copies_of_each_platform_apart() {
    let usb_stick = TempDir::new().unwrap();
    let folder = TempDir::new().unwrap();
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    session.set_second_folder(Some(usb_stick.path().to_owned()));
    session.copy_to_second_folder().unwrap();
    session
        .set_platform(PlatformNumber::new(3).unwrap())
        .unwrap();
    session.copy_to_second_folder().unwrap();

    let mut platforms: Vec<_> = copies(usb_stick.path())
        .into_iter()
        .map(|copy| Session::open(copy).unwrap().platform().get())
        .collect();
    platforms.sort_unstable();
    platforms.dedup();
    assert_eq!(platforms, [2, 3]);
    assert_eq!(fs::read_dir(usb_stick.path()).unwrap().count(), 2);
}

#[test]
fn copies_again_when_the_usb_stick_is_plugged_back_in() {
    let folder = TempDir::new().unwrap();
    let usb_stick = folder.path().join("usb-stick");
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    session.set_second_folder(Some(usb_stick.clone()));

    let error = session.copy_to_second_folder().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert!(!usb_stick.exists());

    fs::create_dir(&usb_stick).unwrap();
    session.copy_to_second_folder().unwrap();
    assert_eq!(copies(&usb_stick).len(), 1);
}

#[test]
fn leaves_no_file_when_creating_fails() {
    let folder = TempDir::new().unwrap();
    fs::create_dir(folder.path().join("lyon.json.tmp")).unwrap();

    let result = Session::create(meet_path(&folder), PLATFORM, meet());

    assert!(matches!(result, Err(SessionError::Io(_))));
    assert!(!meet_path(&folder).exists());
}

#[test]
fn refuses_a_file_from_a_newer_app() {
    let folder = TempDir::new().unwrap();
    let bytes = edited_file(&meet_path(&folder), |json| {
        json["schema_version"] = json!(2);
        json["app_version"] = json!("99.5.0");
        json["added_later"] = json!(true);
    });

    let error = Session::open(meet_path(&folder)).unwrap_err();

    assert_eq!(
        error.to_string(),
        "this file needs OpenStreetmeet 99.5.0 or newer"
    );
    assert_eq!(fs::read(meet_path(&folder)).unwrap(), bytes);
}

#[test]
fn refuses_a_file_with_an_unknown_field() {
    for field in ["/added_later", "/meet/rules/added_later"] {
        let folder = TempDir::new().unwrap();
        let (parent, name) = field.rsplit_once('/').unwrap();
        let bytes = edited_file(&meet_path(&folder), |json| {
            json.pointer_mut(parent).unwrap()[name] = json!(true);
        });

        let result = Session::open(meet_path(&folder));

        assert!(matches!(result, Err(SessionError::Invalid(_))), "{field}");
        assert_eq!(fs::read(meet_path(&folder)).unwrap(), bytes);
    }
}

#[test]
fn refuses_a_file_that_is_not_a_competition() {
    let folder = TempDir::new().unwrap();
    for content in ["", "not JSON", "{}", r#"{ "schema_version": 0 }"#] {
        fs::write(meet_path(&folder), content).unwrap();
        let result = Session::open(meet_path(&folder));
        assert!(
            matches!(result, Err(SessionError::Invalid(_))),
            "{content:?}"
        );
    }
}

#[test]
fn reports_a_missing_file() {
    let folder = TempDir::new().unwrap();
    let result = Session::open(meet_path(&folder));
    assert!(matches!(result, Err(SessionError::Io(_))));
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
}

#[test]
fn refuses_a_file_that_is_already_open() {
    let folder = TempDir::new().unwrap();
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    let error = Session::open(meet_path(&folder)).unwrap_err();
    assert_eq!(error.to_string(), "this file is already open");

    session.record(WITHDRAWAL).unwrap();
    let result = Session::open(meet_path(&folder));
    assert!(matches!(result, Err(SessionError::AlreadyOpen)));

    let recorded = session.meet().clone();
    assert_eq!(reopen(session).meet(), &recorded);
}

#[test]
fn refuses_to_restore_a_file_that_is_open() {
    let folder = TempDir::new().unwrap();
    let mut session = Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    session.record(WITHDRAWAL).unwrap();
    session.record(WITHDRAWAL).unwrap();

    let backups = Session::backups(meet_path(&folder)).unwrap();
    let result = Session::restore(&backups[0]);

    assert!(matches!(result, Err(SessionError::AlreadyOpen)));
    assert_eq!(replaced_files(&folder), Vec::<PathBuf>::new());
    let recorded = session.meet().clone();
    assert_eq!(reopen(session).meet(), &recorded);
}

#[test]
fn locks_a_restored_file() {
    let folder = TempDir::new().unwrap();
    damaged_file(&folder);
    let backups = Session::backups(meet_path(&folder)).unwrap();
    let _restored = Session::restore(&backups[0]).unwrap();
    let result = Session::open(meet_path(&folder));
    assert!(matches!(result, Err(SessionError::AlreadyOpen)));
}

#[cfg(unix)]
#[test]
fn opens_the_file_behind_a_link() {
    let folder = TempDir::new().unwrap();
    let elsewhere = TempDir::new().unwrap();
    let link = elsewhere.path().join("link.json");
    Session::create(meet_path(&folder), PLATFORM, meet()).unwrap();
    std::os::unix::fs::symlink(meet_path(&folder), &link).unwrap();

    let mut session = Session::open(&link).unwrap();
    session.save(renamed("Open de Paris")).unwrap();
    let result = Session::open(meet_path(&folder));
    assert!(matches!(result, Err(SessionError::AlreadyOpen)));
    drop(session);

    assert!(link.is_symlink());
    let opened = Session::open(meet_path(&folder)).unwrap();
    assert_eq!(opened.meet(), &renamed("Open de Paris"));
    let backup_times = |path: &Path| -> Vec<_> {
        let backups = Session::backups(path).unwrap();
        backups.iter().map(Backup::time).collect()
    };
    assert_eq!(backup_times(&link).len(), 1);
    assert_eq!(backup_times(&link), backup_times(opened.path()));
}

/// Creates a competition file with one backup, then damages the file.
///
/// Returns the id of the meet.
fn damaged_file(folder: &TempDir) -> MeetId {
    let mut session = Session::create(meet_path(folder), PLATFORM, meet()).unwrap();
    session.save(renamed("Open de Paris")).unwrap();
    fs::write(meet_path(folder), "damaged").unwrap();
    session.meet_id()
}

fn replaced_files(folder: &TempDir) -> Vec<PathBuf> {
    fs::read_dir(folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_str().unwrap().contains("lyon.replaced-"))
        .collect()
}

#[test]
fn restores_the_newest_backup_of_a_damaged_file() {
    let folder = TempDir::new().unwrap();
    let meet_id = damaged_file(&folder);
    assert!(Session::open(meet_path(&folder)).is_err());

    let backups = Session::backups(meet_path(&folder)).unwrap();
    let restored = Session::restore(&backups[0]).unwrap();

    assert_eq!(restored.meet(), &renamed("Open de Paris"));
    assert_eq!(restored.meet_id(), meet_id);
    assert_eq!(restored.platform(), PLATFORM);
    assert_eq!(reopen(restored).meet(), &renamed("Open de Paris"));
    let replaced = replaced_files(&folder);
    assert_eq!(replaced.len(), 1);
    assert_eq!(fs::read(&replaced[0]).unwrap(), b"damaged");
}

#[test]
fn restores_a_backup_of_a_missing_file() {
    let folder = TempDir::new().unwrap();
    damaged_file(&folder);
    fs::remove_file(meet_path(&folder)).unwrap();

    let backups = Session::backups(meet_path(&folder)).unwrap();
    Session::restore(&backups[0]).unwrap();

    Session::open(meet_path(&folder)).unwrap();
    assert_eq!(replaced_files(&folder), Vec::<PathBuf>::new());
}

#[test]
fn lists_backups_newest_first() {
    let folder = TempDir::new().unwrap();
    assert_eq!(
        Session::backups(meet_path(&folder)).unwrap(),
        Vec::<Backup>::new()
    );

    let backups = folder.path().join("lyon.backups");
    fs::create_dir(&backups).unwrap();
    for hour in ["08", "10", "09"] {
        fs::write(backups.join(format!("2027-05-15T{hour}-30-00Z.json")), "").unwrap();
    }

    let times = Session::backups(meet_path(&folder))
        .unwrap()
        .iter()
        .map(|backup| backup.time().to_rfc3339())
        .collect::<Vec<_>>();
    assert_eq!(
        times,
        [
            "2027-05-15T10:30:00+00:00",
            "2027-05-15T09:30:00+00:00",
            "2027-05-15T08:30:00+00:00",
        ]
    );
}

#[test]
fn changes_nothing_when_the_backup_is_damaged_too() {
    let folder = TempDir::new().unwrap();
    damaged_file(&folder);
    for entry in fs::read_dir(folder.path().join("lyon.backups")).unwrap() {
        fs::write(entry.unwrap().path(), "damaged too").unwrap();
    }

    let backups = Session::backups(meet_path(&folder)).unwrap();
    let result = Session::restore(&backups[0]);

    assert!(matches!(result, Err(SessionError::Invalid(_))));
    assert_eq!(fs::read(meet_path(&folder)).unwrap(), b"damaged");
    assert_eq!(replaced_files(&folder), Vec::<PathBuf>::new());
}

#[test]
fn puts_the_file_back_when_restoring_fails() {
    let folder = TempDir::new().unwrap();
    damaged_file(&folder);
    fs::create_dir(folder.path().join("lyon.json.tmp")).unwrap();

    let backups = Session::backups(meet_path(&folder)).unwrap();
    let result = Session::restore(&backups[0]);

    assert!(matches!(result, Err(SessionError::Io(_))));
    assert_eq!(fs::read(meet_path(&folder)).unwrap(), b"damaged");
    assert_eq!(replaced_files(&folder), Vec::<PathBuf>::new());
}
