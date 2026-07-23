# Navmesh crate

`condor-pathfinding-navmesh` (`condor_navmesh`) owns static/prepared navmesh
runtime, Channel Search, TA*, TRA*, and optional Polyanya routing.

- Depend only on core, geometry, and external libraries. Never depend on grid
  or the root facade.
- `polyanya` is opt-in; do not make it a default feature or use it outside its
  feature gate.
- Keep private candidates beside their mature navmesh family and unreexported.
  In particular, do not create a candidate-specific feature, fixture, target,
  or experiment route.
- The `navmesh` target owns fixture-free source semantics. Harness owns
  conformance and exact oracle cases; bench owns captures and reports. Keep
  corpus loaders, fixtures, and capture code out of this crate.
- Preserve the public `polygonal` compatibility namespace unless its API
  ownership is deliberately redesigned.
- Follow root `AGENTS.md` for shared hygiene and validation rules.
