# Design -- practical-navmesh-foundation-v0

## Summary

The repo's navmesh lane is currently exact-only:

- deterministic manual navmesh substrate
- reusable exact-search/oracle contract
- one exact algorithm (`Polyanya`)

The next honest practical step is not another full algorithm family. It is the
shared corridor/funnel substrate that later practical families and exact
families can reuse.

## Research basis

- Polyanya and its positioning versus TA* / TRA*:
  `https://www.ijcai.org/proceedings/2017/0070.pdf`
- Local discovery:
  `src/navmesh.rs`, `src/polyanya.rs`, `fixtures/navmesh_pack_v0.toml`, and
  `docs/continuous-competitor-portfolio-v0.md`

Planning implication:

- keep the current exact adapter packet first
- extract corridor/funnel infrastructure next
- leave Channel Search / TA* / TRA* as follow-on bounded packets

## Proposed shape

- Build corridor/portal infrastructure on top of the reusable exact navmesh
  adapter surface.
- Extract the existing tautening behavior from `Polyanya` into a shared
  funnel/string-pulling utility.
- Add practical starter fixtures that exercise corridor-specific semantics
  before another navmesh family lands.

## Key design choices

Make corridor/funnel work a first-class packet.

Why:

- the repo already proved adapter logic is reusable infrastructure
- `Polyanya` currently holds the closest thing to a funnel post-pass privately
- later practical families should not each reinvent corridor extraction

Defer Channel Search / TA* / TRA*.

Why:

- those algorithms should land on top of a stabilized corridor substrate
- otherwise the first practical family would still hide reusable geometry
  policy internally
- the repo already has a clear staged order for this lane

Keep off-mesh links out of the first practical packet.

Why:

- they widen the navmesh substrate and path-validity rules materially
- current portals still model shared boundary segments only
- corridor/funnel work is valuable without that substrate change

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

