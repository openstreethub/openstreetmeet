use std::collections::{BTreeMap, BTreeSet};

use osm_domain::{Entry, EntryId, Event, EventKind, Meet, PlatformNumber, ShortText};
use thiserror::Error;

use crate::file::{CompetitionFile, SessionError};

/// A merge that is ready to apply.
///
/// Call [`Session::prepare_merge`](crate::Session::prepare_merge) to create one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merge {
    pub(crate) before: Meet,
    pub(crate) merged: Meet,
}

/// An error returned when two competition files cannot be merged.
#[derive(Debug, Error)]
pub enum MergeError {
    /// The other file cannot be opened, or the merged meet cannot be saved.
    #[error(transparent)]
    File(#[from] SessionError),
    /// The files belong to different meets.
    #[error("this file belongs to another meet")]
    OtherMeet,
    /// Both files record events for the same platform.
    #[error("both files are set up as platform {}", .0.get())]
    SamePlatform(PlatformNumber),
    /// The files hold different events with the same id.
    #[error("the files hold different events with the same number on platform {}", .0.get())]
    ConflictingEvents(PlatformNumber),
    /// Each file holds events of these athletes that the other does not.
    #[error("both files have new events for {}", join(.0))]
    RecordedInBoth(Vec<ShortText>),
    /// The files do not start with the same rules.
    #[error("the files start with different rules")]
    DifferentRules,
    /// The rules changed in both files during the meet.
    #[error("the rules changed in both files")]
    RulesChangedInBoth,
    /// The files hold different data for these athletes.
    #[error("the files hold different data for {}", join(.0))]
    DifferentEntries(Vec<ShortText>),
    /// The meet changed since the merge was prepared.
    #[error("the meet changed since the merge was prepared")]
    MeetChanged,
}

fn join(names: &[ShortText]) -> String {
    let names: Vec<_> = names.iter().map(ShortText::as_str).collect();
    names.join(", ")
}

pub fn prepare(ours: &CompetitionFile, theirs: &CompetitionFile) -> Result<Merge, MergeError> {
    if ours.meet_id != theirs.meet_id {
        return Err(MergeError::OtherMeet);
    }
    if ours.platform == theirs.platform {
        return Err(MergeError::SamePlatform(ours.platform));
    }
    let (ours, theirs) = (&ours.meet, &theirs.meet);
    if ours.initial_rules() != theirs.initial_rules() {
        return Err(MergeError::DifferentRules);
    }

    let entries = merge_entries(&ours.entries, &theirs.entries)?;
    let events = merge_events(ours.events(), theirs.events(), &entries)?;
    let mut merged = Meet::new(
        ours.details.clone(),
        ours.initial_rules().clone(),
        entries,
        ours.inventory.clone(),
    );
    for event in events {
        merged.record(event);
    }
    Ok(Merge {
        before: ours.clone(),
        merged,
    })
}

fn merge_entries(ours: &[Entry], theirs: &[Entry]) -> Result<Vec<Entry>, MergeError> {
    let mut entries = ours.to_vec();
    let mut different = Vec::new();
    for entry in theirs {
        match ours.iter().find(|ours| ours.id == entry.id) {
            None => entries.push(entry.clone()),
            Some(ours) if ours != entry => different.push(ours.name.clone()),
            Some(_) => {}
        }
    }
    if different.is_empty() {
        Ok(entries)
    } else {
        Err(MergeError::DifferentEntries(different))
    }
}

/// Returns the events of both logs, in the order they replay.
fn merge_events(
    ours: &[Event],
    theirs: &[Event],
    entries: &[Entry],
) -> Result<Vec<Event>, MergeError> {
    let by_id = |events: &[Event]| -> BTreeMap<_, _> {
        events
            .iter()
            .map(|event| (event.id, event.clone()))
            .collect()
    };
    let (mut merged, their_events) = (by_id(ours), by_id(theirs));
    if let Some((id, _)) = their_events
        .iter()
        .find(|&(id, event)| merged.get(id).is_some_and(|ours| ours != event))
    {
        return Err(MergeError::ConflictingEvents(id.platform));
    }

    let only_ours = || {
        merged
            .values()
            .filter(|event| !their_events.contains_key(&event.id))
    };
    let only_theirs = || {
        their_events
            .values()
            .filter(|event| !merged.contains_key(&event.id))
    };
    if only_ours().any(changes_rules) && only_theirs().any(changes_rules) {
        return Err(MergeError::RulesChangedInBoth);
    }
    let our_entries: BTreeSet<EntryId> = only_ours().filter_map(|e| e.kind.entry_id()).collect();
    let their_entries: BTreeSet<EntryId> =
        only_theirs().filter_map(|e| e.kind.entry_id()).collect();
    if !our_entries.is_disjoint(&their_entries) {
        let names = entries
            .iter()
            .filter(|entry| our_entries.contains(&entry.id) && their_entries.contains(&entry.id))
            .map(|entry| entry.name.clone());
        return Err(MergeError::RecordedInBoth(names.collect()));
    }

    merged.extend(their_events);
    Ok(merged.into_values().collect())
}

const fn changes_rules(event: &Event) -> bool {
    matches!(event.kind, EventKind::RulesChanged { .. })
}
