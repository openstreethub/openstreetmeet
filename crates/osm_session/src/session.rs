use std::path::{Path, PathBuf};

use osm_domain::{Meet, PlatformNumber};

use crate::file::{self, CompetitionFile, MeetId, SessionError};

/// A meet opened from its competition file.
#[derive(Debug)]
pub struct Session {
    path: PathBuf,
    file: CompetitionFile,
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
        Ok(Self { path, file })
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
        Ok(Self { path, file })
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

    /// Returns the last saved meet.
    #[must_use]
    pub const fn meet(&self) -> &Meet {
        &self.file.meet
    }

    /// Returns the id of the meet, the same in every copy of its file.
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
