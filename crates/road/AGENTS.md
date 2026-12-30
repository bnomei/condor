# Road crate

## Mission

Own lane-aware route search in `condor-pathfinding-road` (`condor_road`).

## Scope

`RoadGraph` and `RoadDijkstra` search the caller's snapshot of legal turns.

## Do

- Preserve connector identity and deterministic equal-cost choices.
- Keep behavior tests beside the implementation and public import checks in `product_surface`.

## Do not

- Do not import maps, vehicle rules or signal policy. The caller supplies legal moves and costs.
- Depend only on `condor-pathfinding-core` inside the workspace.

## Validation

Run `just test-road-lib`, `just clippy-road-lib` and `just test-road-example`.

## Related

`src/lib.rs`, `Cargo.toml`, root `examples/road_turns.rs` and `CONTRIBUTING.md`.

## Escalate when

A change requires a new dependency edge or alters the caller's graph contract.
