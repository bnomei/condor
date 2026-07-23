# Consumer examples

## Mission

Show the exact caller-owned Rust code for the published `condor` facade.

## Scope

Each example demonstrates one problem model after a consumer depends on Cargo
package `condor-pathfinding` as Rust crate `condor`.

## Do

- Import the curated facade, for example `use condor::{AStar, Grid, Pathfinder};`.
- Keep an example self-contained and runnable without local corpora, artifacts,
  or developer capture setup.

## Do not

- Do not import owner crates, harness, bench, Lab, fixtures, or generated evidence.
- Do not put capture, seed, benchmark, or inspection programs here; they belong
  in `dev/condor-bench/examples/`.

## Validation

Use `just check-example <name>` for one changed example. Preserve its
`required-features` entry in root `Cargo.toml`.

## Related

`Cargo.toml`, `examples/README.md`, `README.md`, `src/AGENTS.md`, and the root
crate rustdoc in `src/lib.rs` form the consumer-example index.

## Escalate when

An example needs fixture data, generated evidence, an owner-crate import, or a
new feature requirement not already supported by the facade.
