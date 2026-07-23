# Public facade source

`src/` is the consumer-facing `condor` library, published by package
`condor-pathfinding`. It curates imports and owns only the small public
contracts that have intentionally not moved to a domain crate.

- Keep application imports ergonomic: consumers use `condor::{AStar, Grid,
  Pathfinder, ...}`, not owner crates directly.
- Add algorithms and runtime implementation in the owning crate first; expose
  them here only through deliberate, feature-gated re-exports or a documented
  compatibility module.
- Keep root-owned contracts narrow: public artifact errors, the polygon-pack
  adapter, `SolverPortfolio`, and frozen compatibility paths such as
  `any_angle::exact_oracle_v0`.
- Do not add fixture loading, capture/report logic, candidate routes, or
  domain test behavior here. Preserve owner-type identity through re-exports.
- When this surface changes, update `README.md`, crate rustdoc, caller
  examples, and root product-surface tests together.
