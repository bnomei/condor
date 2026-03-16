# C010 interpolated and pragmatic-navmesh gap recheck keep

## Objective

Determine whether the recent growth of interpolated replanning and pragmatic or
exact navmesh descendants has exposed one concrete new correctness or oracle
gap that should emit a bounded packet.

## Evidence reviewed

- `docs/correctness-oracle-v0.md`
- `loops/correctness-oracle-matrix/results.jsonl`
- `tests/interpolated_replanning_foundation_v0.rs`
- `tests/field_d_star_v0.rs`
- `tests/practical_navmesh_v0.rs`
- `tests/tra_star_portal_transition_cache_v0.rs`
- `tests/tra_star_waypoint_database_static_v0.rs`
- `fixtures/practical_navmesh_pack_v0.toml`

## Decision

Keep the lane parked. No spec is emitted.

## Why no spec was emitted

- Interpolated replanning already has explicit invalid-start, invalid-goal,
  no-path, and float-cost witness coverage on the shared interpolated trace
  pack.
- The shared correctness policy already documents interpolated lane semantics
  and continuous or navmesh Level A versus Level B witness rules, including the
  portal-turn freeze boundary.
- The newer pragmatic and exact navmesh descendants preserve baseline walkable
  path, exact-cost-or-better, invalid-start, invalid-goal, and no-path
  semantics against already-landed navmesh surfaces rather than exposing a new
  shared oracle class.
- `practical_navmesh_pack_v0.toml` still acts as a narrow substrate fixture
  pack for corridor and funnel behavior; the live repo does not yet show a
  repeated ad hoc executable helper gap that would justify a new shared Level A
  portal-turn helper packet.

## Exact next move

Keep `correctness-oracle-matrix` parked until one new problem model, fixture
schema, or repeated executable witness-helper gap becomes real beyond the
current interpolated and navmesh oracle policy.
