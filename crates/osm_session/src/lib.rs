//! The open meet and its competition file.
//!
//! A [`Session`] holds a [`Meet`](osm_domain::Meet) and saves it to one JSON file.
//! See [`osm_domain`] for the domain logic.
//!
//! When you change what the file contains, increase `SCHEMA_VERSION` in `file.rs`.

mod backup;
mod file;
mod lock;
mod merge;
mod second_folder;
mod session;

pub use backup::Backup;
pub use file::{MeetId, SessionError};
pub use merge::{EntryConflict, Merge, MergeError};
pub use session::Session;
