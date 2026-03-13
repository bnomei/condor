# C076 Navmesh Exact Search Contract Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C076`.

## Hypothesis

Once the repo has a deterministic manual navmesh substrate, the next
higher-leverage bounded packet might be `polyanya-v0`; however, if the repo
still lacks a stable exact navmesh search contract and exact navmesh oracles,
then one smaller reusable packet should come first.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C075-navmesh-foundation-first-wave-keep.md`
- inspect `docs/pathfinding-program.md`
- inspect `docs/continuous-competitor-portfolio-v0.md`
- inspect `src/navmesh.rs`
- inspect `tests/navmesh_foundation_v0.rs`
- inspect `specs/index.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Program leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| emit `navmesh-exact-search-contract-v0` | high | opens the reusable exact-search/evaluator surface for all future navmesh algorithms | low-medium | selected |
| emit `polyanya-v0` directly | medium-high | valuable first exact navmesh family, but would mix reusable contract/oracle work with first algorithm logic | medium-high | deferred |
| emit `channel-search-family-v0` | medium | useful later, but intentionally sequenced after one exact navmesh lane exists | high | deferred |
| emit another geometry or triangulation packet | low | current convex-cell navmesh geometry is already sufficient for the first navmesh-family branch | medium | deferred |
| reopen weighted warehouse work | medium | still valuable later, but the branch remains honestly parked behind narrower mechanism evidence | medium | deferred |

Key evidence:

- the current navmesh substrate already validates convex cells, portals, point
  location, and disconnected-region semantics
- the current navmesh public surface still stops at reachability and does not
  yet expose a stable exact navmesh algorithm contract
- the current starter navmesh pack still encodes reachability-only expectations
  rather than exact reachable-oracle semantics
- the primary Polyanya source positions the algorithm on convex navigation
  meshes, so the missing repo gate is the exact-search/evaluator surface rather
  than another geometry packet

Source note:

- Michael Cui, Daniel Harabor, Alban Grastien, "Compromise-free Pathfinding on
  a Navigation Mesh" (IJCAI 2017), https://www.ijcai.org/proceedings/2017/0070.pdf

## Decision

- Keep the selection cycle.
- Emit `navmesh-exact-search-contract-v0` as the next ready bounded packet.
- Keep `polyanya-v0` as the leading next algorithm packet after the exact
  navmesh contract and oracle surface exists.
