# Grid crate

`condor-pathfinding-grid` (`condor_grid`) owns all discrete-grid runtime
substrate and algorithms: search, preprocessing, any-angle, replanning, flow
fields, and MAPF. The root facade re-exports this API for consumers.

- Depend only on core and external libraries. Do not add root-facade,
  geometry, navmesh, harness, or bench implementation dependencies.
- Keep runtime algorithms and private not-yet-ready candidates beside their
  mature family. Candidates use that family's normal tests; never add an
  experiment crate, feature, fixture, test target, or harness route.
- Use the narrow explicit target matching the work: `grid_core`,
  `grid_preprocessing`, `any_angle`, `replanning`, or `mapf`. Focused any-angle
  work uses `just test-any-angle-case <filter>`.
- Harness owns corpus conformance and oracle differentials; bench owns capture
  and performance evidence. Do not embed their fixtures or reports here.
- Follow root `AGENTS.md` for shared hygiene and validation rules.
