# Core crate

`condor-pathfinding-core` (`condor_core`) owns only neutral cross-domain
primitives: shared search outcome/cost/statistics contracts and `Point2`.

- Keep this crate dependency-free. Domain crates may depend on core; core must
  not depend on grid, geometry, navmesh, the facade, harness, bench, or Lab.
- Do not add domain algorithms, corpus loaders, fixtures, capture/report code,
  or facade compatibility policy here.
- `Point2` is a shared coordinate primitive, not ownership of polygonal or
  navmesh behavior.
- Prefer source-unit tests beside the contract. Add an integration target only
  when a cross-module contract genuinely requires one.
- Follow root `AGENTS.md` for shared hygiene and validation rules.
