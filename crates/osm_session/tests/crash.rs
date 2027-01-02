//! Kills a program while it saves, then checks the competition file.

use std::env;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, ChildStderr, Command, Stdio};
use std::thread;
use std::time::Duration;

use osm_domain::{EntryAction, EntryId, EventKind, Meet, PlatformNumber};
use osm_session::{Session, SessionError};
use tempfile::TempDir;

const FILE_VARIABLE: &str = "OSM_SESSION_CRASH_FILE";
const ROUNDS: u64 = 30;

#[test]
fn keeps_every_confirmed_event_when_killed() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("lyon.json");
    create(&path);

    for round in 0..ROUNDS {
        let confirmed = record_then_kill(&path, Duration::from_micros(round * 700));
        let saved = Session::open(&path).unwrap().meet().events().len();
        assert!(
            saved == confirmed || saved == confirmed + 1,
            "round {round}: {confirmed} events confirmed, {saved} saved"
        );
    }
}

#[test]
fn refuses_a_file_open_in_another_process() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("lyon.json");
    create(&path);

    let (mut program, mut output) = start_recording(&path);
    output.read_line(&mut String::new()).unwrap();
    let result = Session::open(&path);
    program.kill().unwrap();
    program.wait().unwrap();

    assert!(matches!(result, Err(SessionError::AlreadyOpen)));
    Session::open(&path).unwrap();
}

fn create(path: &Path) {
    let meet: Meet =
        serde_json::from_str(include_str!("../../osm_domain/tests/fixtures/meet.json")).unwrap();
    Session::create(path, PlatformNumber::new(1).unwrap(), meet).unwrap();
}

/// Runs [`records_until_killed`] in another process.
fn start_recording(path: &Path) -> (Child, BufReader<ChildStderr>) {
    let mut program = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "records_until_killed",
            "--ignored",
            "--nocapture",
        ])
        .env(FILE_VARIABLE, path)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let output = BufReader::new(program.stderr.take().unwrap());
    (program, output)
}

/// Returns the number of events the other process confirmed.
fn record_then_kill(path: &Path, delay: Duration) -> usize {
    let (mut program, mut output) = start_recording(path);
    let mut confirmations = String::new();
    output.read_line(&mut confirmations).unwrap();
    thread::sleep(delay);
    program.kill().unwrap();
    program.wait().unwrap();
    output.read_to_string(&mut confirmations).unwrap();

    let (complete_lines, _) = confirmations.rsplit_once('\n').unwrap();
    complete_lines.lines().last().unwrap().parse().unwrap()
}

#[test]
#[ignore = "run by the other tests in another process"]
fn records_until_killed() {
    let Some(path) = env::var_os(FILE_VARIABLE) else {
        return;
    };
    let mut session = Session::open(path).unwrap();
    loop {
        let withdrawal = EventKind::Entry {
            id: EntryId(1),
            action: EntryAction::Withdrawn { reason: None },
        };
        session.record(withdrawal).unwrap();
        eprintln!("{}", session.meet().events().len());
    }
}
