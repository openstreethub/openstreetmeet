use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

use crate::file::{SessionError, with_suffix};

/// An exclusive lock on a competition file.
///
/// The lock is released when this value is dropped, or when the process ends.
///
/// It is held on a separate `<path>.lock` file, because each save replaces the
/// competition file. The lock file is never deleted: two sessions could otherwise
/// lock the same path.
#[derive(Debug)]
pub struct FileLock {
    _file: File,
}

impl FileLock {
    /// Acquires the lock, without waiting for it.
    ///
    /// # Errors
    ///
    /// Returns [`SessionError::AlreadyOpen`] if another session holds the lock, or
    /// [`SessionError::Io`] if the lock file cannot be opened or locked.
    pub fn acquire(path: &Path) -> Result<Self, SessionError> {
        let file = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(with_suffix(path, ".lock"))?;
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(SessionError::AlreadyOpen),
            Err(TryLockError::Error(error)) => Err(error.into()),
        }
    }
}

/// Returns the file that a symbolic link points to, or the path itself if it is
/// not a link.
pub fn follow_link(path: PathBuf) -> io::Result<PathBuf> {
    if path.is_symlink() {
        fs::canonicalize(path)
    } else {
        Ok(path)
    }
}
