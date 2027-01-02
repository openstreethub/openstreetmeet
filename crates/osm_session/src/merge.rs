use std::collections::{BTreeMap, BTreeSet};
use std::mem;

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
    differences: Vec<Difference>,
}

impl Merge {
    /// Returns the entries that differ between the files.
    ///
    /// Show them to the user before you apply the merge.
    #[must_use]
    pub fn differences(&self) -> &[Difference] {
        &self.differences
    }
}

/// An entry that differs between two files.
///
/// The merge keeps the version of the platform the athlete lifts on. If only one
/// file holds a bodyweight, both versions show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    pub kept: Entry,
    pub discarded: Entry,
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
    /// The files use the same entry for two athletes.
    #[error("the files use the same entry for {} and {}", .ours.as_str(), .theirs.as_str())]
    DifferentAthletes { ours: ShortText, theirs: ShortText },
    /// These athletes lift on a different platform in each file.
    #[error("the files disagree on the platform of {}", join(.0))]
    DifferentPlatforms(Vec<ShortText>),
    /// The files hold different data for these athletes, who lift on neither
    /// platform.
    #[error("the files hold different data for {}, who lift on neither platform", join(.0))]
    OtherPlatform(Vec<ShortText>),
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
    if ours.meet.initial_rules() != theirs.meet.initial_rules() {
        return Err(MergeError::DifferentRules);
    }

    let (entries, differences) = merge_entries(ours, theirs)?;
    let (ours, theirs) = (&ours.meet, &theirs.meet);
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
        differences,
    })
}

/// Returns the entries of both files, with the differences between them.
fn merge_entries(
    ours: &CompetitionFile,
    theirs: &CompetitionFile,
) -> Result<(Vec<Entry>, Vec<Difference>), MergeError> {
    let mut entries = ours.meet.entries.clone();
    let mut differences = Vec::new();
    let (mut moved, mut unknown) = (Vec::new(), Vec::new());
    for mut their_entry in theirs.meet.entries.iter().cloned() {
        let Some(entry) = entries.iter_mut().find(|entry| entry.id == their_entry.id) else {
            entries.push(their_entry);
            continue;
        };
        entry.bodyweight = entry.bodyweight.or(their_entry.bodyweight);
        their_entry.bodyweight = their_entry.bodyweight.or(entry.bodyweight);
        if *entry == their_entry {
            continue;
        }
        if entry.name != their_entry.name && entry.date_of_birth != their_entry.date_of_birth {
            return Err(MergeError::DifferentAthletes {
                ours: entry.name.clone(),
                theirs: their_entry.name,
            });
        }

        let lifts_on = platform(entry);
        if lifts_on != platform(&their_entry) {
            moved.push(entry.name.clone());
        } else if lifts_on == Some(ours.platform) {
            differences.push(Difference {
                kept: entry.clone(),
                discarded: their_entry,
            });
        } else if lifts_on == Some(theirs.platform) {
            let discarded = mem::replace(entry, their_entry.clone());
            differences.push(Difference {
                kept: their_entry,
                discarded,
            });
        } else {
            unknown.push(entry.name.clone());
        }
    }

    if !moved.is_empty() {
        return Err(MergeError::DifferentPlatforms(moved));
    }
    if !unknown.is_empty() {
        return Err(MergeError::OtherPlatform(unknown));
    }
    Ok((entries, differences))
}

fn platform(entry: &Entry) -> Option<PlatformNumber> {
    entry.flight.map(|flight| flight.platform)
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
