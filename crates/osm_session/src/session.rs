use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Utc};
use osm_domain::{Event, EventKind, Meet, PlatformNumber};

use crate::backup::{self, Backup};
use crate::file::{self, CompetitionFile, MeetId, SessionError};
use crate::lock::{self, FileLock};
use crate::merge::{self, Merge, MergeError};
use crate::second_folder::SecondFolder;

/// A meet opened from its competition file.
///
/// The file stays locked until the session is dropped, so no other session can
/// open it.
#[derive(Debug)]
pub struct Session {
    path: PathBuf,
    file: CompetitionFile,
    backup_error: Option<io::Error>,
    second_folder: Option<SecondFolder>,
    _lock: FileLock,
}

impl Session {
    const fn new(path: PathBuf, file: CompetitionFile, lock: FileLock) -> Self {
        Self {
            path,
            file,
            backup_error: None,
            second_folder: None,
            _lock: lock,
        }
    }

    /// Creates a competition file for a new meet.
    ///
    /// The session records events for `platform`.
    ///
    /// # Errors
    ///
    /// Returns [`SessionError::AlreadyExists`] if there is already a file at
    /// `path`, [`SessionError::AlreadyOpen`] if that file is open, or
    /// [`SessionError::Io`] if the file cannot be written or locked.
    pub fn create(
        path: impl Into<PathBuf>,
        platform: PlatformNumber,
        meet: Meet,
    ) -> Result<Self, SessionError> {
        let path = path.into();
        let lock = FileLock::acquire(&path)?;
        let file = CompetitionFile::new(MeetId::random(), platform, meet);
        file::create(&path, &file)?;
        Ok(Self::new(path, file, lock))
    }

    /// Opens a competition file.
    ///
    /// # Errors
    ///
    /// Returns [`SessionError::AlreadyOpen`] if another session has the file open,
    /// [`SessionError::TooNew`] if a newer version of the app wrote it,
    /// [`SessionError::Invalid`] if it is not a competition file, or
    /// [`SessionError::Io`] if it cannot be read or locked.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, SessionError> {
        let path = lock::follow_link(path.into())?;
        // Fail before `FileLock::acquire` creates a lock file for a missing file.
        fs::metadata(&path)?;
        let lock = FileLock::acquire(&path)?;
        let file = file::read(&path)?;
        Ok(Self::new(path, file, lock))
    }

    /// Returns the backups of a competition file, newest first.
    ///
    /// # Errors
    ///
    /// Returns an error if the backup folder cannot be read.
    pub fn backups(path: impl AsRef<Path>) -> io::Result<Vec<Backup>> {
        backup::list(&lock::follow_link(path.as_ref().to_owned())?)
    }

    /// Replaces a competition file with one of its backups, and opens it.
    ///
    /// The replaced file is kept next to it, under another name.
    ///
    /// # Errors
    ///
    /// Returns [`SessionError::AlreadyOpen`] if the competition file is open, the
    /// same errors as [`open`](Self::open) if the backup cannot be opened,
    /// [`SessionError::AlreadyExists`] if there is already a file where the
    /// replaced one would go, or [`SessionError::Io`] if a file cannot be written.
    /// The competition file then stays in place.
    pub fn restore(backup: &Backup) -> Result<Self, SessionError> {
        let path = backup.competition().to_owned();
        let lock = FileLock::acquire(&path)?;
        let file = backup::restore(backup, now())?;
        Ok(Self::new(path, file, lock))
    }

    /// Replaces the meet and writes it to the file.
    ///
    /// Also backs up the file every few minutes. If a backup fails, the meet stays
    /// saved: show [`backup_error`](Self::backup_error) to the user.
    ///
    /// # Errors
    ///
    /// Returns [`SessionError::Io`] if the file cannot be written. The session
    /// then keeps the last saved meet.
    pub fn save(&mut self, meet: Meet) -> Result<(), SessionError> {
        self.write(self.platform(), meet)
    }

    /// Changes the platform that the session records events for, and saves it.
    ///
    /// Call it on a copy of a competition file to run another platform of the same
    /// meet. Recorded events keep their platform.
    ///
    /// # Errors
    ///
    /// Returns [`SessionError::Io`] if the file cannot be written. The session
    /// then keeps its platform.
    pub fn set_platform(&mut self, platform: PlatformNumber) -> Result<(), SessionError> {
        self.write(platform, self.meet().clone())
    }

    /// Prepares to merge another platform's file into this one.
    ///
    /// Changes nothing until you call [`apply_merge`](Self::apply_merge): show the
    /// [`conflicts`](Merge::conflicts) to the user before. The merged
    /// meet has the athletes and events of both files, and keeps the details and
    /// the plates of this one. A bodyweight recorded in only one file is kept.
    ///
    /// # Errors
    ///
    /// Returns an error if the other file cannot be opened, or if the files cannot
    /// be merged. See [`MergeError`] for the reasons.
    pub fn prepare_merge(&self, path: impl AsRef<Path>) -> Result<Merge, MergeError> {
        merge::prepare(&self.file, &file::read(path.as_ref())?)
    }

    /// Replaces the meet with the merged one and saves it.
    ///
    /// # Errors
    ///
    /// Returns [`MergeError::MeetChanged`] if the meet changed since the merge was
    /// prepared, or [`MergeError::File`] if the file cannot be written. The session
    /// then keeps its meet.
    pub fn apply_merge(&mut self, merge: Merge) -> Result<(), MergeError> {
        if merge.before != *self.meet() {
            return Err(MergeError::MeetChanged);
        }
        self.save(merge.merged)?;
        Ok(())
    }

    fn write(&mut self, platform: PlatformNumber, meet: Meet) -> Result<(), SessionError> {
        let file = CompetitionFile::new(self.meet_id(), platform, meet);
        file::replace(&self.path, &file)?;
        self.file = file;

        let now = now();
        let backed_up = backup::back_up_if_due(&self.path, &self.file, now);
        if matches!(backed_up, Ok(true))
            && let Some(folder) = &mut self.second_folder
        {
            folder.start_copy(&self.path, &self.file, now);
        }
        self.backup_error = backed_up.err();
        Ok(())
    }

    /// Records what happened on the session's platform and saves the meet.
    ///
    /// Check the event against the rules first, for example with
    /// [`validate_declaration`](osm_domain::validate_declaration).
    ///
    /// # Errors
    ///
    /// Returns [`SessionError::Io`] if the file cannot be written. The event is
    /// then not recorded.
    pub fn record(&mut self, kind: EventKind) -> Result<(), SessionError> {
        let mut meet = self.meet().clone();
        meet.record(Event {
            id: meet.next_event_id(self.platform()),
            timestamp_ms: now().timestamp_millis(),
            kind,
        });
        self.save(meet)
    }

    /// Chooses a second folder that receives a copy of each backup, or stops the
    /// copies with `None`.
    ///
    /// Choose a folder on another disk, for example a USB stick, so that the results
    /// survive the loss of the computer. Copies run in the background: a slow disk
    /// never delays [`save`](Self::save) or [`record`](Self::record). If a copy fails,
    /// the meet stays saved: show [`second_folder_error`](Self::second_folder_error) to
    /// the user.
    ///
    /// Each platform of a meet has its own subfolder in `folder`, which keeps the
    /// newest 50 copies. Sessions of different platforms can therefore share a folder.
    /// Each copy is a complete competition file: pass its path to
    /// [`open`](Self::open) to use it.
    ///
    /// The competition file does not store this choice, so make it again each time you
    /// open the meet.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use osm_session::Session;
    ///
    /// let mut session = Session::open("lyon.json")?;
    /// session.set_second_folder(Some("/mnt/backups".into()));
    ///
    /// // Run the meet, then copy the latest results before closing it.
    /// session.copy_to_second_folder()?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn set_second_folder(&mut self, folder: Option<PathBuf>) {
        self.second_folder = folder.map(SecondFolder::new);
    }

    /// Copies the last saved meet to the second folder, and waits for the copy.
    ///
    /// Call it before you drop the session: the last backup can be a few minutes older
    /// than the meet. Does nothing if there is no second folder.
    ///
    /// This method blocks until the copy is written to the disk. If a copy is already
    /// running in the background, it waits for that one first.
    ///
    /// # Errors
    ///
    /// Returns an error of kind [`NotFound`](io::ErrorKind::NotFound) if the second
    /// folder does not exist, or another [`io::Error`] if it cannot be read or written.
    ///
    /// The competition file does not change and the session stays open, so you can
    /// call this method again.
    pub fn copy_to_second_folder(&mut self) -> io::Result<()> {
        self.second_folder
            .as_mut()
            .map_or(Ok(()), |folder| folder.copy(&self.path, &self.file, now()))
    }

    /// Returns why the last copy to the second folder failed, or `None` if it
    /// succeeded.
    ///
    /// Copies run in the background, so a failure appears here some time after the
    /// save that started the copy. Returns an error of kind
    /// [`ResourceBusy`](io::ErrorKind::ResourceBusy) if a copy was still running when
    /// the next one was due.
    pub fn second_folder_error(&mut self) -> Option<&io::Error> {
        self.second_folder.as_mut()?.error()
    }

    /// Returns why the last backup failed, or `None` if it succeeded.
    #[must_use]
    pub const fn backup_error(&self) -> Option<&io::Error> {
        self.backup_error.as_ref()
    }

    /// Returns the last saved meet.
    #[must_use]
    pub const fn meet(&self) -> &Meet {
        &self.file.meet
    }

    /// Returns the id of the meet.
    #[must_use]
    pub const fn meet_id(&self) -> MeetId {
        self.file.meet_id
    }

    /// Returns the platform that the session records events for.
    #[must_use]
    pub const fn platform(&self) -> PlatformNumber {
        self.file.platform
    }

    /// Returns the path of the competition file.
    ///
    /// If the session was opened through a symbolic link, this is the file the link
    /// points to.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn now() -> DateTime<Utc> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since_epoch| since_epoch.as_millis().try_into().ok())
        .and_then(DateTime::from_timestamp_millis)
        .unwrap_or_default()
}
