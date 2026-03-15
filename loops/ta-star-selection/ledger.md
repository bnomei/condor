# Ledger — ta-star-selection

## Current baseline

- `channel-search-v0` is implemented and closed.
- The pragmatic navmesh family is no longer a valid single packet.

## Best known result

- C001 emitted `specs/ta-star-v0/` as the bounded second pragmatic-navmesh
  descendant.

## Active hypothesis

- `TA*` is the next honest bounded descendant after `channel-search-v0`, and it can be emitted as a repeated-refinement spec without reopening the full family.

## In Flight

- None.

## Blocked

- None.

## Next cycle

- Reserve `T001` in `specs/ta-star-v0/tasks.md` for implementation.

## Spec candidates

- `ta-star-v0` emitted by C001.

## Notes

- C001 kept the loop by emitting a bounded `TA*` packet that stays inside one
  repeated-refinement policy.
- `TRA*`, preprocessing-heavy acceleration, and family rebundling remain
  explicitly deferred.
