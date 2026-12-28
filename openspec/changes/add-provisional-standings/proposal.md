# Proposal

## Why

Places exist only for athletes with a complete total, so nobody has one before
the last lift. The speaker, the coaches and the audience want to know who leads
during the meet.

## What Changes

- `osm_domain` ranks athletes during the meet by the good lifts they have so far.
- It also gives a projected total, which assumes that the declared loads are
  lifted. It is only informative and gives no place.

Out of scope: the screens that show them, provisional places across classes, since
a RIS score needs a complete total, and the load an athlete needs to take the lead,
which deserves its own change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `scoring-ranking`: adds provisional standings and projected totals.

## Impact

- `osm_domain`: rankings. Needs `add-withdrawals` first, for the athletes who are
  out.
