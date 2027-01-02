use std::ffi::OsString;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use chrono::{DateTime, NaiveDateTime, TimeDelta, Utc};

use crate::file::{self, CompetitionFile, SessionError};

const INTERVAL: TimeDelta = TimeDelta::minutes(5);
const MAX_BACKUPS: usize = 50;
const NAME_FORMAT: &str = "%Y-%m-%dT%H-%M-%SZ.json";

/// A backup of a competition file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backup {
    competition: PathBuf,
    time: NaiveDateTime,
}

impl Backup {
    /// Returns when the backup was made.
    #[must_use]
    pub const fn time(&self) -> DateTime<Utc> {
        self.time.and_utc()
    }

    pub(crate) fn competition(&self) -> &Path {
        &self.competition
    }
}

/// Returns the backups of a competition file, newest first.
pub fn list(path: &Path) -> io::Result<Vec<Backup>> {
    let mut times = backup_times(&backup_folder(path))?;
    times.sort_unstable_by(|a, b| b.cmp(a));
    let backups = times.into_iter().map(|time| Backup {
        competition: path.to_owned(),
        time,
    });
    Ok(backups.collect())
}

/// Puts a backup in place of its competition file, which it keeps under another
/// name.
pub fn restore(backup: &Backup, now: DateTime<Utc>) -> Result<CompetitionFile, SessionError> {
    let path = backup.competition();
    let file = file::read(&backup_path(&backup_folder(path), backup.time))?;

    let replaced = replaced_path(path, now.naive_utc());
    if replaced.try_exists()? {
        return Err(SessionError::AlreadyExists);
    }
    let had_file = match fs::rename(path, &replaced) {
        Ok(()) => true,
        Err(error) if error.kind() == ErrorKind::NotFound => false,
        Err(error) => return Err(error.into()),
    };
    file::replace(path, &file).inspect_err(|_| {
        if had_file {
            let _ = fs::rename(&replaced, path);
        }
    })?;
    Ok(file)
}

/// Backs up a competition file if its last backup is at least [`INTERVAL`] old.
///
/// Returns whether it made a backup.
pub fn back_up_if_due(path: &Path, file: &CompetitionFile, now: DateTime<Utc>) -> io::Result<bool> {
    let now = now.naive_utc();
    let folder = backup_folder(path);
    let is_recent = |time: &NaiveDateTime| (TimeDelta::zero()..INTERVAL).contains(&(now - *time));
    if backup_times(&folder)?.iter().any(is_recent) {
        return Ok(false);
    }

    fs::create_dir_all(&folder)?;
    write(&folder, file, now)?;
    Ok(true)
}

/// Writes a backup of the competition file at `path` in a folder chosen by the user.
///
/// See [`Session::set_second_folder`](crate::Session::set_second_folder) for the
/// subfolders.
pub fn copy_to(
    chosen: &Path,
    path: &Path,
    file: &CompetitionFile,
    now: DateTime<Utc>,
) -> io::Result<()> {
    let folder = chosen.join(copy_folder_name(path, file));
    // Create only the subfolder. If the chosen folder is missing, its disk may be
    // disconnected, and creating the folder would put the copy on another disk.
    if let Err(error) = fs::create_dir(&folder)
        && error.kind() != ErrorKind::AlreadyExists
    {
        return Err(error);
    }
    write(&folder, file, now.naive_utc())
}

/// Writes a backup, then deletes the oldest ones beyond [`MAX_BACKUPS`].
///
/// Never deletes the backup it has just written, even if the computer's clock was
/// set back and the others look newer.
fn write(folder: &Path, file: &CompetitionFile, now: NaiveDateTime) -> io::Result<()> {
    let written = backup_path(folder, now);
    file::replace(&written, file)?;

    let mut others: Vec<_> = backup_times(folder)?
        .into_iter()
        .map(|time| backup_path(folder, time))
        .filter(|backup| *backup != written)
        .collect();
    others.sort_unstable();
    let excess = (others.len() + 1).saturating_sub(MAX_BACKUPS);
    for backup in &others[..excess] {
        fs::remove_file(backup)?;
    }
    Ok(())
}

fn backup_folder(path: &Path) -> PathBuf {
    path.with_extension("backups")
}

/// Returns the name of the subfolder for the copies of one platform of a meet.
///
/// The meet id separates two meets whose files have the same name, and the platform
/// separates the files of one meet, which share its id.
fn copy_folder_name(path: &Path, file: &CompetitionFile) -> OsString {
    let mut name = path.file_stem().unwrap_or_default().to_owned();
    let platform = file.platform.get();
    name.push(format!("-platform-{platform}-{}.backups", file.meet_id));
    name
}

fn backup_path(folder: &Path, time: NaiveDateTime) -> PathBuf {
    folder.join(time.format(NAME_FORMAT).to_string())
}

fn replaced_path(path: &Path, time: NaiveDateTime) -> PathBuf {
    path.with_extension(format!("replaced-{}", time.format(NAME_FORMAT)))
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
    fn never_overwrites_a_replaced_file() {
        let folder = TempDir::new().unwrap();
        let path = folder.path().join("lyon.json");
        back_up_if_due(&path, &file(), start()).unwrap();
        let backup = &list(&path).unwrap()[0];
        fs::write(&path, "damaged").unwrap();

        restore(backup, start()).unwrap();
        let result = restore(backup, start());

        assert!(matches!(result, Err(SessionError::AlreadyExists)));
        let replaced = folder
            .path()
            .join("lyon.replaced-2027-05-15T08-30-00Z.json");
        assert_eq!(fs::read(replaced).unwrap(), b"damaged");
        file::read(&path).unwrap();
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
