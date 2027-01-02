use crate::{AttemptId, AttemptTable, Entry, EntryId, Mass, Rules};

pub fn raised_load(
    entries: &[Entry],
    rules: &Rules,
    attempts: &AttemptTable,
    id: AttemptId,
) -> Option<Mass> {
    let attempt = attempts.get(id);
    let declared = attempt.load?;
    if !attempt.targets_record {
        return Some(declared);
    }

    let mut records: Vec<_> = attempts
        .record_lifts(id.lift)
        .filter(|&(holder, _)| compete_for_same_record(entries, holder, id.entry))
        .map(|(_, load)| load)
        .collect();
    records.sort_unstable();

    let minimum_jump = rules.lifts[id.lift].minimum_jump.get();
    Some(records.into_iter().fold(declared, |load, record| {
        if load == record {
            load + minimum_jump
        } else {
            load
        }
    }))
}

fn compete_for_same_record(entries: &[Entry], a: EntryId, b: EntryId) -> bool {
    let find = |id| entries.iter().find(|entry| entry.id == id);
    let (Some(a), Some(b)) = (find(a), find(b)) else {
        return false;
    };
    let platform = |entry: &Entry| entry.flight.map(|flight| flight.platform);
    a.id != b.id
        && a.sex == b.sex
        && a.weight_class == b.weight_class
        && a.division == b.division
        && platform(a) == platform(b)
}
