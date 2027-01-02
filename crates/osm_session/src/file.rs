use std::fmt;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use osm_domain::{Meet, PlatformNumber};
use serde::{Deserialize, Serialize, de::Error as _};
use thiserror::Error;
use uuid::Uuid;

const SCHEMA_VERSION: u32 = 1;

/// A stable id that identifies the same meet across different files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MeetId(Uuid);

impl MeetId {
    pub(crate) fn random() -> Self {
        Self(Uuid::new_v4())
    }
}

impl fmt::Display for MeetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// An error returned when creating, opening or saving a competition file.
#[derive(Debug, Error)]
pub enum SessionError {
    /// There is already a file at this path.
    #[error("there is already a file at this path")]
    AlreadyExists,
    /// A newer version of the app wrote the file.
    #[error("this file needs OpenStreetmeet {app_version} or newer")]
    TooNew {
        /// The version of the app that wrote the file.
        app_version: String,
    },
    /// The file is not a valid competition file.
    #[error("this is not a valid competition file: {0}")]
    Invalid(#[from] serde_json::Error),
    /// The file cannot be read or written.
    #[error(transparent)]
    Io(#[from] io::Error),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompetitionFile {
    schema_version: u32,
    app_version: String,
    pub meet_id: MeetId,
    pub platform: PlatformNumber,
    pub meet: Meet,
}

impl CompetitionFile {
    pub fn new(meet_id: MeetId, platform: PlatformNumber, meet: Meet) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            meet_id,
            platform,
            meet,
        }
    }
}

#[derive(Deserialize)]
struct Versions {
    schema_version: u32,
    app_version: String,
}

pub fn read(path: &Path) -> Result<CompetitionFile, SessionError> {
    let json = fs::read(path)?;
    let Versions {
        schema_version,
        app_version,
    } = serde_json::from_slice(&json)?;
    if schema_version > SCHEMA_VERSION {
        return Err(SessionError::TooNew { app_version });
    }
    if schema_version < SCHEMA_VERSION {
        return Err(serde_json::Error::custom("unknown schema version").into());
    }
    Ok(serde_json::from_slice(&json)?)
}

pub fn create(path: &Path, file: &CompetitionFile) -> Result<(), SessionError> {
    File::create_new(path).map_err(|error| match error.kind() {
        ErrorKind::AlreadyExists => SessionError::AlreadyExists,
        _ => SessionError::Io(error),
    })?;
    replace(path, file).inspect_err(|_| {
        let _ = fs::remove_file(path);
    })
}

/// Writes the whole file under another name first, so a crash never leaves a
/// partial competition file.
pub fn replace(path: &Path, file: &CompetitionFile) -> Result<(), SessionError> {
    let json = serde_json::to_vec_pretty(file).map_err(io::Error::from)?;
    let temporary = temporary_path(path);

    let mut output = File::create(&temporary)?;
    output.write_all(&json)?;
    output.sync_all()?;
    drop(output);

    fs::rename(&temporary, path)?;
    sync_folder(path)?;
    Ok(())
}

fn temporary_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".tmp");
    name.into()
}

/// Makes the rename survive a power cut, which Unix only guarantees once the
/// folder is synced.
#[cfg(unix)]
fn sync_folder(path: &Path) -> io::Result<()> {
    let folder = match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    File::open(folder)?.sync_all()
}

#[cfg(not(unix))]
fn sync_folder(_: &Path) -> io::Result<()> {
    Ok(())
}
