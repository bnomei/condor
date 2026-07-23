# Consumer examples

These are caller-owned examples for the published `condor` facade. They show
what a downstream application writes after depending on package
`condor-pathfinding` as Rust crate `condor`.

- Import only the curated public facade, for example
  `use condor::{AStar, Grid, Pathfinder};`. Do not import owner crates,
  harness, bench, Lab, fixtures, or generated evidence.
- Keep each example focused on one problem model and runnable without a local
  corpus, tracked artifact, or developer-only capture setup.
- Add or rename examples only when the root manifest declares the matching
  consumer-facing example and `README.md` links to the current name.
- Put capture, seed, benchmark, and inspection programs in
  `dev/condor-bench/examples/`, not here.
- Preserve the root facade's feature requirements; do not make examples a
  backdoor to private candidates or implementation crates.
