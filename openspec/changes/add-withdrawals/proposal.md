# Proposal

## Why

Once an athlete declares a load, nothing can take them out of the lifting order
except a judgment. An athlete who skips their 3rd squat, leaves injured or is
disqualified stays next in line, and the table has to enter a no lift that never
happened. Results also need to tell a disqualification from a bomb-out.

## What Changes

- The table can skip an attempt. It leaves the lifting order and gets no
  proposed load, unlike an attempt not declared yet.
- The table can withdraw an athlete from the meet, and reverse it. The athlete keeps
  their results, and their place if their total is complete.
- The officials can disqualify an athlete, and reverse it, with a name and a
  reason. The athlete keeps their attempts but holds no total and no place.
- A disqualified athlete's record no longer raises the pending record attempts of
  other athletes.
- Each of these is an event in the log.

An athlete who never shows up is withdrawn like any other. The export to
OpenStreetLifting writes `no_show` for a withdrawn athlete with no judged attempt.

Out of scope: that export, the screens for these actions, the declaration timer,
and athletes without a bodyweight.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `attempts`: adds skipped attempts, withdrawal and disqualification, and changes
  the event list, the head judge override and the proposed load to match.
- `scoring-ranking`: a disqualified athlete holds no total and no place.

## Impact

- `osm_domain`: events, attempt table, declaration checks, proposed load,
  lifting order, totals and rankings.
- `add-desktop-poc`: the scoring table needs these actions, and the results page
  needs to mark disqualified athletes and export no-shows. That change is updated
  separately.
