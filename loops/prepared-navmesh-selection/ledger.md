# Ledger — prepared-navmesh-selection

## Current baseline

- `channel-search-v0` and `ta-star-v0` are implemented and closed.
- No next pragmatic-navmesh spec is implementation-ready.

## Best known result

- `C001` emitted `prepared-navmesh-foundation-v0` as the next honest bounded
  packet after `ta-star-v0`.

## Active hypothesis

- The next honest packet is a prepared-navmesh substrate packet, not direct `tra-star-v0`.

## In Flight

- None. `C001` completed with `emit-spec`.

## Blocked

- None.

## Next cycle

- Reserve `T001` in `specs/prepared-navmesh-foundation-v0/tasks.md`.

## Spec candidates

- `prepared-navmesh-foundation-v0` emitted in `C001`.

## Notes

- This loop is purely for narrowing the next control-plane step after `ta-star-v0`.
- `C001` kept the loop because the repo evidence distinguishes a reusable
  builder/prepared navmesh substrate from any direct `TRA*` descendant:
  current pragmatic navmesh descendants remain one-shot, while
  `src/hierarchical.rs` already shows the repo's preprocess-aware pattern is a
  builder plus prepared artifact split.
