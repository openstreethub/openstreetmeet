use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

use chrono::{DateTime, Utc};

use crate::backup;
use crate::file::CompetitionFile;

/// A folder that receives a copy of each backup.
///
/// Copies run in a thread of their own, one at a time, so that a slow disk never
/// delays a save. Dropping this value does not wait for the copy that is running.
#[derive(Debug)]
pub struct SecondFolder {
    path: PathBuf,
    running: Option<JoinHandle<io::Result<()>>>,
    error: Option<io::Error>,
}

impl SecondFolder {
    pub const fn new(path: PathBuf) -> Self {
        Self {
            path,
            running: None,
            error: None,
        }
    }

    /// Starts a copy of the competition file at `competition`, without waiting for it.
    ///
    /// If the previous copy is still running, starts nothing and reports it in
    /// [`error`](Self::error), since its disk may no longer respond.
    pub fn start_copy(&mut self, competition: &Path, file: &CompetitionFile, now: DateTime<Utc>) {
        self.collect_finished();
        if self.running.is_some() {
            let message = "the previous copy has not finished";
            self.error = Some(io::Error::new(ErrorKind::ResourceBusy, message));
            return;
        }

        let (folder, competition, file) = (self.path.clone(), competition.to_owned(), file.clone());
        let copy = move || backup::copy_to(&folder, &competition, &file, now);
        match thread::Builder::new().spawn(copy) {
            Ok(running) => self.running = Some(running),
            Err(error) => self.error = Some(error),
        }
    }

    /// Copies the competition file at `competition`, and waits for the copy.
    pub fn copy(
        &mut self,
        competition: &Path,
        file: &CompetitionFile,
        now: DateTime<Utc>,
    ) -> io::Result<()> {
        // Copies made in the same second share a name, so let the running one finish
        // before writing a newer one. Its result no longer matters.
        if let Some(running) = self.running.take() {
            let _ = running.join();
        }
        backup::copy_to(&self.path, competition, file, now)?;
        self.error = None;
        Ok(())
    }

    /// Returns why the last finished copy failed, or `None` if it succeeded.
    pub fn error(&mut self) -> Option<&io::Error> {
        self.collect_finished();
        self.error.as_ref()
    }

    fn collect_finished(&mut self) {
        if let Some(finished) = self.running.take_if(|running| running.is_finished()) {
            let result = finished
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("the copy stopped unexpectedly")));
            self.error = result.err();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::mpsc;
    use std::time::Duration;

    use osm_domain::{Meet, PlatformNumber};
    use tempfile::TempDir;

    use super::*;
    use crate::MeetId;

    const COMPETITION: &str = "lyon.json";

    fn file() -> CompetitionFile {
        let meet: Meet =
            serde_json::from_str(include_str!("../../osm_domain/tests/fixtures/meet.json"))
                .unwrap();
        CompetitionFile::new(MeetId::random(), PlatformNumber::new(1).unwrap(), meet)
    }

    fn now() -> DateTime<Utc> {
        "2027-05-15T08:30:00Z".parse().unwrap()
    }

    fn wait_for_running_copy(second_folder: &SecondFolder) {
        while second_folder
            .running
            .as_ref()
            .is_some_and(|running| !running.is_finished())
        {
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn reports_a_copy_that_does_not_finish() {
        let folder = TempDir::new().unwrap();
        let mut second_folder = SecondFolder::new(folder.path().to_owned());
        let (unblock, blocked) = mpsc::channel::<()>();
        second_folder.running = Some(thread::spawn(move || {
            blocked.recv().unwrap();
            Ok(())
        }));
        assert!(second_folder.error().is_none());

        second_folder.start_copy(Path::new(COMPETITION), &file(), now());

        let error = second_folder.error().unwrap();
        assert_eq!(error.kind(), ErrorKind::ResourceBusy);
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);

        unblock.send(()).unwrap();
        wait_for_running_copy(&second_folder);
        assert!(second_folder.error().is_none());
    }

    #[test]
    fn keeps_the_newest_of_two_copies_made_in_the_same_second() {
        let folder = TempDir::new().unwrap();
        let mut second_folder = SecondFolder::new(folder.path().to_owned());
        let newest = file();
        let mut older = newest.clone();
        older.meet.entries.clear();
        let path = folder.path().to_owned();
        let (finish, finished) = mpsc::channel();
        second_folder.running = Some(thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            let result = backup::copy_to(&path, Path::new(COMPETITION), &older, now());
            finish.send(()).unwrap();
            result
        }));

        second_folder
            .copy(Path::new(COMPETITION), &newest, now())
            .unwrap();
        finished.recv().unwrap();

        let subfolder = fs::read_dir(folder.path()).unwrap().next().unwrap();
        let copy = subfolder.unwrap().path().join("2027-05-15T08-30-00Z.json");
        assert_eq!(crate::file::read(&copy).unwrap().meet, newest.meet);
    }

    #[test]
    fn reports_a_copy_that_panics() {
        let mut second_folder = SecondFolder::new(PathBuf::new());
        second_folder.running = Some(thread::spawn(|| panic!("expected by this test")));
        wait_for_running_copy(&second_folder);
        assert!(second_folder.error().is_some());
    }
}
