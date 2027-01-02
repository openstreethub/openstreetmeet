use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Utc};
use osm_domain::{Event, EventKind, Meet, PlatformNumber};

use crate::backup;
use crate::file::{self, CompetitionFile, MeetId, SessionError};

/// A meet opened from its competition file.
#[derive(Debug)]
pub struct Session {
    path: PathBuf,
    file: CompetitionFile,
    backup_error: Option<io::Error>,
}

impl Session {
    /// Creates a competition file for a new meet.
    ///
    /// `platform` is the platform that this laptop runs.
    ///
    /// # Errors
    ///
    /// Returns [`SessionError::AlreadyExists`] if there is already a file at
    /// `path`, or [`SessionError::Io`] if the file cannot be written.
    pub fn create(
        path: impl Into<PathBuf>,
        platform: PlatformNumber,
        meet: Meet,
    ) -> Result<Self, SessionError> {
        let path = path.into();
        let file = CompetitionFile::new(MeetId::random(), platform, meet);
        file::create(&path, &file)?;
        Ok(Self {
            path,
            file,
            backup_error: None,
        })
    }

    /// Opens a competition file.
    ///
    /// # Errors
    ///
    /// Returns [`SessionError::TooNew`] if a newer version of the app wrote the
    /// file, [`SessionError::Invalid`] if it is not a competition file, or
    /// [`SessionError::Io`] if it cannot be read.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, SessionError> {
        let path = path.into();
        let file = file::read(&path)?;
        Ok(Self {
            path,
            file,
            backup_error: None,
        })
    }

    /// Replaces the meet and writes it to the file.
    ///
    /// # Errors
    ///
    /// Returns [`SessionError::Io`] if the file cannot be written. The session
    /// then keeps the last saved meet.
    pub fn save(&mut self, meet: Meet) -> Result<(), SessionError> {
        let file = CompetitionFile::new(self.file.meet_id, self.file.platform, meet);
        file::replace(&self.path, &file)?;
        self.file = file;
        Ok(())
    }

    /// Records what happened on this laptop's platform and saves the meet.
    ///
    /// Also backs up the file every few minutes. If a backup fails, the event stays
    /// recorded: show [`backup_error`](Self::backup_error) to the user.
    ///
    /// Check the event against the rules first, for example with
    /// [`validate_declaration`](osm_domain::validate_declaration).
    ///
    /// # Errors
    ///
    /// Returns [`SessionError::Io`] if the file cannot be written. The event is
    /// then not recorded.
    pub fn record(&mut self, kind: EventKind) -> Result<(), SessionError> {
        let now = now();
        let mut meet = self.meet().clone();
        meet.record(Event {
            id: meet.next_event_id(self.platform()),
            timestamp_ms: now.timestamp_millis(),
            kind,
        });
        self.save(meet)?;
        self.backup_error = backup::back_up_if_due(&self.path, &self.file, now).err();
        Ok(())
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

    /// Returns the platform that this laptop runs.
    #[must_use]
    pub const fn platform(&self) -> PlatformNumber {
        self.file.platform
    }

    /// Returns the path of the competition file.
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
