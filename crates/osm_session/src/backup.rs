use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use chrono::{DateTime, NaiveDateTime, TimeDelta, Utc};

use crate::file::{self, CompetitionFile};

const INTERVAL: TimeDelta = TimeDelta::minutes(5);
const MAX_BACKUPS: usize = 50;
const NAME_FORMAT: &str = "%Y-%m-%dT%H-%M-%SZ.json";

/// Backs up a competition file if its last backup is at least [`INTERVAL`] old.
///
/// Keeps the newest [`MAX_BACKUPS`] and deletes the others.
pub fn back_up_if_due(path: &Path, file: &CompetitionFile, now: DateTime<Utc>) -> io::Result<()> {
    let now = now.naive_utc();
    let folder = backup_folder(path);
    let mut backups = backup_times(&folder)?;
    let is_recent = |time: &NaiveDateTime| (TimeDelta::zero()..INTERVAL).contains(&(now - *time));
    if backups.iter().any(is_recent) {
        return Ok(());
    }

    fs::create_dir_all(&folder)?;
    file::replace(&backup_path(&folder, now), file)?;

    backups.sort_unstable();
    let excess = (backups.len() + 1).saturating_sub(MAX_BACKUPS);
    for &time in &backups[..excess] {
        fs::remove_file(backup_path(&folder, time))?;
    }
    Ok(())
}

fn backup_folder(path: &Path) -> PathBuf {
    path.with_extension("backups")
}

fn backup_path(folder: &Path, time: NaiveDateTime) -> PathBuf {
    folder.join(time.format(NAME_FORMAT).to_string())
}

/// Returns the times of the backups in a folder, ignoring any other file.
fn backup_times(folder: &Path) -> io::Result<Vec<NaiveDateTime>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut times = Vec::new();
    for entry in entries {
        let name = entry?.file_name();
        let time = name
            .to_str()
            .and_then(|name| NaiveDateTime::parse_from_str(name, NAME_FORMAT).ok());
        times.extend(time);
    }
    Ok(times)
}

#[cfg(test)]
mod tests {
    use osm_domain::{Meet, PlatformNumber};
    use tempfile::TempDir;

    use super::*;
    use crate::MeetId;

    fn file() -> CompetitionFile {
        let meet: Meet =
            serde_json::from_str(include_str!("../../osm_domain/tests/fixtures/meet.json"))
                .unwrap();
        CompetitionFile::new(MeetId::random(), PlatformNumber::new(1).unwrap(), meet)
    }

    fn start() -> DateTime<Utc> {
        "2027-05-15T08:30:00Z".parse().unwrap()
    }

    /// Backs up at the given numbers of seconds after the start, then returns
    /// the names in the backup folder.
    fn names_after(folder: &TempDir, seconds: impl IntoIterator<Item = i64>) -> Vec<String> {
        let path = folder.path().join("lyon.json");
        for seconds in seconds {
            let now = start() + TimeDelta::seconds(seconds);
            back_up_if_due(&path, &file(), now).unwrap();
        }
        let mut names: Vec<_> = fs::read_dir(folder.path().join("lyon.backups"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort_unstable();
        names
    }

    #[test]
    fn waits_five_minutes_between_backups() {
        let folder = TempDir::new().unwrap();
        assert_eq!(
            names_after(&folder, [0, 1, 299, 300, 599]),
            ["2027-05-15T08-30-00Z.json", "2027-05-15T08-35-00Z.json"]
        );
    }

    #[test]
    fn keeps_the_newest_fifty() {
        let folder = TempDir::new().unwrap();
        let names = names_after(&folder, (0..52).map(|backup| backup * 300));
        assert_eq!(names.len(), 50);
        assert_eq!(names[0], "2027-05-15T08-40-00Z.json");
        assert_eq!(names[49], "2027-05-15T12-45-00Z.json");
    }

    #[test]
    fn backs_up_after_the_clock_is_set_back() {
        let folder = TempDir::new().unwrap();
        assert_eq!(
            names_after(&folder, [3600, 0, 1]),
            ["2027-05-15T08-30-00Z.json", "2027-05-15T09-30-00Z.json"]
        );
    }

    #[test]
    fn leaves_other_files_alone() {
        let folder = TempDir::new().unwrap();
        fs::create_dir(folder.path().join("lyon.backups")).unwrap();
        fs::write(folder.path().join("lyon.backups/before finals.json"), "").unwrap();
        let names = names_after(&folder, (0..51).map(|backup| backup * 300));
        assert_eq!(names.len(), 51);
        assert_eq!(names[50], "before finals.json");
    }

    #[test]
    fn writes_a_file_that_opens() {
        let folder = TempDir::new().unwrap();
        let path = folder.path().join("lyon.json");
        let file = file();
        back_up_if_due(&path, &file, start()).unwrap();

        let backup = backup_path(&backup_folder(&path), start().naive_utc());
        let opened = file::read(&backup).unwrap();
        assert_eq!(opened.meet_id, file.meet_id);
        assert_eq!(opened.meet, file.meet);
    }
}
