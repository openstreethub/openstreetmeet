use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

use crate::file::{SessionError, with_suffix};

/// Locks a competition file until the returned file is closed.
///
/// The lock is on a separate file because each save replaces the competition
/// file. Keep the lock file after closing: another app may already have it open.
pub fn acquire(path: &Path) -> Result<File, SessionError> {
    let lock = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(with_suffix(path, ".lock"))?;
    match lock.try_lock() {
        Ok(()) => Ok(lock),
        Err(TryLockError::WouldBlock) => Err(SessionError::AlreadyOpen),
        Err(TryLockError::Error(error)) => Err(error.into()),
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
