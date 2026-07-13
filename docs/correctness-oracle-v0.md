# Correctness and Oracle v0

This document is the output artifact for `correctness-oracle-matrix/C001`.
It defines what `condor` will mean by "correct" before the project starts
comparing faster algorithms on larger corpora.

## 1. Purpose

The correctness lane exists to prevent the project from optimizing against
ambiguous success criteria.

`v0` should answer:

- what counts as a valid path
- when we require exact optimality
- when exact path shape matters and when it does not
- how no-path cases are represented
- which fixture classes belong in correctness before they belong in benchmarks

## 2. Core Assumptions for v0

Until a later loop changes them explicitly, `v0` correctness is lane-specific
instead of pretending every algorithm shares one movement contract:

- uniform grid fixtures use 4-way cardinal movement and blocked cells remain
  non-traversable
- weighted grid fixtures use the same movement-validity rules as uniform grid
  fixtures, but optimality is judged by cumulative traversal cost instead of
  geometric step count
- interpolated replanning fixtures use continuous-valued endpoints over the
  existing grid walkability and traversal-cost substrate, with float-cost
  optimality judged by the lane-specific interpolation model
- raw polygon fixtures use exact Euclidean piecewise-linear paths inside the
  declared world boundary, with obstacle interiors blocked and obstacle
  edge/vertex boundary contact allowed; one-shot searches validate endpoints
  up front and source-rooted repeated-query surfaces validate the source
  before preprocessing
- navmesh fixtures use exact Euclidean piecewise-linear paths that stay inside
  navmesh coverage and may cross between cells only through declared portal
  segments
- explicit invalid-query outcomes are distinct from explicit no-path outcomes
  whenever the public substrate exposes both
- correctness judgments are made on small deterministic fixtures before
  benchmark-scale maps

## 3. What Counts as a Valid Path

A returned path is valid only if all of the following hold:

- it starts at the requested start coordinate
- it ends at the requested goal coordinate
- every step or segment stays inside the legal walkable domain for the active
  substrate
- every adjacent pair of steps or vertices respects the active movement model

For `v0`, the lane-specific movement contract is:

- uniform and weighted grid: every move must be one cardinal cell and every
  visited cell must be traversable
- interpolated replanning: every polyline segment must stay inside walkable
  grid cells under the lane's interpolation model, and path cost is judged by
  float-valued traversal integral rather than cardinal step count
- raw polygon scenes: every segment must stay in free space, with obstacle
  interiors blocked but obstacle edges and vertices allowed as boundary contact
- navmesh scenes: every segment must stay inside navmesh coverage, and every
  cell transition must occur through a declared portal segment rather than
  through arbitrary shared boundaries

## 4. Oracle Levels

Not every fixture should assert the same thing.
`v0` uses three oracle levels.

### Level A: Exact path and exact cost

Use when:

- the map is tiny
- the shortest path is unique or intentionally canonical
- the path shape itself is important to the test

Good fit:

- straight paths
- single-gap walls
- narrow corridor turns

### Level B: Exact optimal cost, non-canonical path shape

Use when:

- multiple equally short paths may exist
- we still want to prove optimality
- path shape would make the test brittle

Good fit:

- symmetric open areas
- multiple-equal-shortest-path fixtures
- small chokepoint maps with alternate equal-cost entries

### Level C: Reachability or no-path correctness

Use when:

- the key question is whether a path exists
- exact cost is not the main point
- the fixture is better used as a structural smoke case

Good fit:

- disconnected islands
- boxed goals
- smoke variants of larger deterministic synthetic maps

## 5. Tie Handling Policy

Tie handling must not force one arbitrary shortest path unless the fixture is
explicitly designed to do so.

Rules:

- if a fixture has one intended canonical path, use Level A
- if multiple shortest paths are acceptable, use Level B
- for Level B, assert optimal cost and validity, not exact step sequence
- benchmark fixtures should never fail just because a different but equally valid shortest path was returned
- for raw polygon and navmesh fixtures, exact Euclidean cost is the primary
  invariant; witness-path shape should be treated as canonical only when the
  geometry makes that intent explicit
- valid boundary-touching polylines with the same optimal cost belong in Level
  B, not in brittle exact-shape assertions

### Continuous witness policy

For raw polygon and navmesh Level B fixtures, the manifest `witness_path` is a
proof witness for one exact legal answer, not a replay requirement for every
algorithm.

Rules:

- raw polygon Level B outputs may touch a different legal obstacle vertex or
  slide along the same legal boundary-contact interval, and may elide or
  insert collinear intermediate points, as long as endpoint match, free-space
  validity, and exact Euclidean cost hold
- source-rooted polygon shortest-path maps are judged per query on returned
  validity and exact cost; they do not need to replay the fixture witness
  turns exactly
- navmesh Level B outputs may cross a portal at a different equal-cost point
  or use a different equal-cost portal route, and may elide or insert
  collinear intermediate points, as long as endpoint match, portal legality,
  and exact Euclidean cost hold
- promote a continuous or navmesh fixture to Level A when it must freeze a
  specific obstacle-contact witness, portal endpoint, or portal-subsegment
  corner choice

## 6. No-Path Policy

No-path fixtures are first-class correctness cases.

For a no-path result to be correct:

- the algorithm must report that no path exists
- it must not return a bogus path
- it may still report search stats

Tests should prefer explicit no-path assertions over inferring no-path from an
empty or malformed path shape.

## 7. Invalid Query Policy

Invalid queries are first-class correctness cases when the public contract
exposes them.

Rules:

- do not collapse invalid-start or invalid-goal outcomes into generic no-path
  results
- judge invalid-query surfaces before shortest-path optimality, because an
  endpoint outside the legal domain is a contract error rather than a failed
  search
- keep invalid-query fixtures substrate-local and API-surface-specific
- navmesh queries expose invalid-start and invalid-goal outcomes directly and
  should assert those exact results
- interpolated replanning queries expose invalid-start, invalid-goal, and
  no-path outcomes explicitly and should assert those exact results
- one-shot raw polygon searches validate both endpoints before search
- source-rooted raw polygon shortest-path maps validate the source during
  preprocessing; goal legality should be asserted with polygon validation
  helpers before relying on query-time no-path assertions

## 8. v0 Fixture Classes

These fixture classes should exist before broad benchmark comparison begins.

### Class 1: Reachable unique-path toys

Purpose:

- exact path-shape validation

Examples:

- straight path
- single-gap wall
- narrow corridor turn

Oracle level:

- Level A

### Class 2: Unreachable toys

Purpose:

- prove no-path behavior

Examples:

- unreachable split
- boxed goal
- disconnected island

Oracle level:

- Level C

### Class 3: Multi-shortest-path toys

Purpose:

- prevent brittle path-shape tests when many answers are equally correct

Examples:

- open-room symmetry
- tie-heavy crossroad
- multiple-equal-shortest-path fixtures

Oracle level:

- Level B

### Class 4: Structural chokepoint cases

Purpose:

- validate that an algorithm still returns a correct path through constrained structure

Examples:

- bottleneck corridor
- single bridge
- sparse island connector

Oracle level:

- Level A for tiny cases
- Level B for symmetric variants

### Class 5: Weighted detour toys

Purpose:

- reserve correctness space for Dijkstra or A*

Examples:

- short geometric route with higher cost
- longer geometric detour with lower total cost

Oracle level:

- Level B

Status:

- implemented now that weighted semantics and the weighted correctness pack
  exist

### Class 6: Continuous polygon exact-cost scenes

Purpose:

- prove exact Euclidean optimality without discretizing the world into grids

Examples:

- straight-line visibility
- exact detour around one or more simple obstacles
- boundary-contact scenes where the optimal witness touches obstacle edges or
  vertices legally
- symmetric detours where multiple obstacle-contact witnesses have the same
  exact Euclidean cost

Oracle level:

- Level A when one witness polyline is intentionally canonical
- Level B when multiple optimal polylines are equally valid

Witness note:

- Level B fixture manifests still store one exact proof witness, but algorithms
  may return a different legal equal-cost polyline

### Class 7: Continuous polygon blocked scenes

Purpose:

- prove explicit no-path semantics on the raw polygon substrate

Examples:

- world-spanning separator obstacle
- blocked top/bottom or left/right partition

Oracle level:

- Level C

### Class 8: Raw polygon endpoint-validation fixtures

Purpose:

- keep invalid-source and invalid-goal coverage explicit on raw polygon
  validation entry points, especially the source-rooted repeated-query lane

Examples:

- one-shot request with an endpoint on a sealed boundary edge
- source-rooted preprocessing with a source on a sealed boundary edge
- repeated-query goal inside an obstacle or outside traversable free space

Oracle level:

- invalid-query assertions at the validation or preprocess layer

### Class 9: Exact navmesh reachable fixtures

Purpose:

- prove exact Euclidean cost and legal portal-respecting witness paths on the
  navmesh substrate

Examples:

- straight two-cell passage
- wide portal passage where multiple crossing points are equally optimal
- bend fixture that forces a portal-subsegment corner choice

Oracle level:

- Level A when the portal geometry forces a single intended witness
- Level B when multiple portal-respecting polylines are equally optimal

Witness note:

- Level B navmesh fixtures may accept different equal-cost portal crossing
  points or equal-cost portal routes; reserve Level A for fixtures that
  intentionally freeze a portal-subsegment turn or endpoint choice

### Class 11: Navmesh exactness discriminator fixtures

Purpose:

- freeze topological and numeric traps that distinguish globally exact navmesh
  routing from first-corridor TRA* heuristics
- provide an independent portal-corner visibility oracle authority for the
  current `f64` navmesh domain

Examples:

- equal-hop corridors where sorted-cell BFS commits to a longer geometry
- longer-hop corridors that are geometrically shorter than the first corridor
- duplicate cell-pair portals, portal-endpoint turns, and boundary endpoint cases
- disconnected, ring, dead-end, winding-order, and numeric edge cases
- frozen TRA* evidence fixtures that record `documented_tra_star_cost` without
  treating TRA* suboptimality as a CI regression gate

Oracle level:

- Level A for canonical direct-visibility and forced-turn witnesses
- Level B for symmetric or portal-placement variants
- Level C for disconnected and invalid-query fixtures

Tolerance policy:

- manifest witness validation keeps legacy absolute `1e-9`
- oracle/solver differentials use scale-aware
  `abs(a - b) <= max(1e-10 * max(1, abs(a), abs(b)), 1e-9)`

Witness note:

- TRA* evidence fixtures document frozen suboptimal costs as corpus evidence.
  They do not assert that production TRA* must remain suboptimal forever.

### Class 10: Navmesh invalid-query and disconnected fixtures

Purpose:

- keep invalid coverage and disconnected coverage distinct on the public
  navmesh surface

Examples:

- start outside coverage
- goal outside coverage
- disconnected islands with both endpoints valid but unreachable

Oracle level:

- invalid-query assertions for outside-coverage endpoints
- Level C for disconnected but valid in-coverage queries

## 9. Mapping to Corpus v0

The current corpus policy in `docs/map-corpus-v0.md` maps cleanly into
correctness work:

- Tier 0 -> main source for Level A, B, and C correctness fixtures
- Tier 1 -> only small deterministic smoke fixtures should enter correctness in `v0`
- Tier 2 -> benchmark-first, not correctness-first
- Tier 3 -> deferred
- Tier 4 -> selective correctness use when the case is small and intentional
- raw polygon and navmesh packs are correctness-first deterministic continuous
  substrates, not replacements for the grid benchmark packs

## 10. Assertions by Fixture Type

Use this matrix when writing tests:

| Fixture class | Path validity | Exact cost | Exact path shape | No-path assertion | Invalid-query assertion |
| --- | --- | --- | --- | --- | --- |
| Reachable unique-path toys | required | required | required | n/a | n/a |
| Unreachable toys | n/a | n/a | n/a | required | n/a |
| Multi-shortest-path toys | required | required | not required | n/a | n/a |
| Structural chokepoints | required | usually required | only when unique | n/a | n/a |
| Weighted detour toys | required | required | not required | n/a | n/a |
| Continuous polygon exact-cost scenes | required | required | only when canonical | n/a | n/a |
| Continuous polygon blocked scenes | n/a | n/a | n/a | required | n/a |
| Raw polygon endpoint-validation fixtures | n/a | n/a | n/a | n/a | required |
| Exact navmesh reachable fixtures | required | required | only when canonical | n/a | n/a |
| Navmesh invalid-query fixtures | n/a | n/a | n/a | n/a | required |
| Navmesh disconnected fixtures | n/a | n/a | n/a | required | n/a |
| Navmesh exactness discriminator fixtures | required | required | only when canonical | n/a | n/a |

## 11. Operational Descendants

This policy has already produced these bounded descendants:

- `path-validation-helpers-v0`: shared helpers for valid-path, exact-cost, and
  no-path assertions on the grid lane
- `weighted-correctness-fixture-pack-v0`: manifest-backed weighted smoke
  correctness on the frozen weighted benchmark pack
- `uniform-benchmark-correctness-fixture-pack-v0`: manifest-backed uniform
  smoke correctness on the frozen uniform benchmark pack
- `continuous-polygonal-foundation-v0`: raw polygon-scene oracle metadata plus
  reusable polygon validity helpers
- `continuous-shortest-path-map-v0`: a source-rooted repeated-query polygon
  surface that reuses the raw polygon validity contract, including
  preprocess-time source validation and explicit no-path on valid blocked goals
- `grid-reachability-island-index-v0`: reusable connected-component index for
  the current 4-way grid contract that supports deterministic no-path
  short-circuiting for disconnected valid start/goal pairs
- `navmesh-foundation-v0` and `navmesh-exact-search-contract-v0`: deterministic
  navmesh validity, invalid-query, no-path, and exact-path oracle surfaces
- `any-angle-exact-oracle-v0`: independent corner-visibility oracle for the
  frozen integer-grid any-angle domain in `docs/any-angle-geometry-v0.md`,
  with corpus `fixtures/any_angle_correctness_pack_v0.toml`. The oracle is the
  correctness authority for Euclidean optimality on that domain; production
  `Anya` still delegates to `ThetaStar` and is not certified by this oracle.
- `navmesh-exact-discriminator-v1`, `navmesh-corner-visibility-oracle`, and
  `navmesh-ordered-portal-funnel-oracle`: two bounded independent authorities in
  `tests/support/navmesh_exact_oracle.rs` (portal-corner visibility graph plus
  exhaustive deduplicated simple-corridor canonical ordered-portal funnel capped
  at eight cells), with corpus `fixtures/navmesh_exact_discriminator_pack_v1.toml`
  and differential tests in `tests/navmesh_exact_discriminator_v1.rs`. Frozen
  fixtures assert both authorities agree on reachability and exact cost. Opt-in
  generated ladder scale above eight cells checks corner reachability only.
  Production `TRAStarBuilder` is not globally exact; frozen TRA* evidence costs
  are documentation, not failing suboptimality assertions.

No additional spec is required just to clarify the current continuous and
navmesh correctness policy; that gap is resolved by this shared baseline.

## 12. Decision Summary

Keep:

- three oracle levels
- explicit tie-handling rules
- correctness-first use of Tier 0 fixtures
- lane-specific movement contracts for grid, weighted, raw polygon, and
  navmesh correctness
- continuous and navmesh Level B witness paths as proof witnesses unless a
  fixture explicitly freezes obstacle-contact or portal-turn events
- raw polygon endpoint validation as an API-surface-specific contract: one-shot
  request validation, source-preprocess validation, and query-time no-path only
  for already-valid goals
- explicit invalid-query semantics where the public substrate exposes them

Reject for now:

- forcing exact path shape on every shortest-path fixture
- mixing large benchmark fixtures into correctness by default
- collapsing invalid-query outcomes into generic no-path results
- forcing source-rooted polygon `query()` calls to double as a new invalid-goal
  result surface before the public contract asks for that distinction
