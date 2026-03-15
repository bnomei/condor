# Ledger — tra-star-selection

## Current baseline

- `channel-search-v0`, `ta-star-v0`, and `prepared-navmesh-foundation-v0` are implemented and closed.
- `src/navmesh/prepared.rs` now provides the reusable builder or prepared substrate required for preprocessing-aware pragmatic-navmesh descendants.
- The next honest descendant is a bounded prepared `TRA*` packet, not a family rebundle.

## Best known result

- C001 emitted `specs/tra-star-v0/` as the first preprocessing-aware pragmatic-navmesh descendant on top of `prepared-navmesh-foundation-v0`.

## Active hypothesis

- Confirmed: the prepared substrate is sufficient to specify one bounded `TRA*` descendant without reopening the broader family lane.

## In Flight

- None.

## Blocked

- None.

## Next cycle

- No follow-on loop cycle required. Recommended next action: reserve `tra-star-v0` task `T001`.

## Spec candidates

- `tra-star-v0` emitted in C001.

## Notes

- `tra-star-v0` explicitly defers family rebundling and unrelated preprocessing-heavy policy choices.
- If implementation surfaces multiple incompatible prepared `TRA*` strategies, stop and open a new control-plane decision instead of widening the spec.
