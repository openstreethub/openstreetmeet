use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

use crate::file::{SessionError, with_suffix};

/// Prevents other sessions from opening a competition file.
///
/// Returns the locked `<path>.lock` file. Drop it to release the lock, but do not
/// delete it from the disk: another app may be opening it.
///
/// The competition file itself cannot hold the lock, because each save replaces it.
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
