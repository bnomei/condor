# Tasks

## Ready

- (none)

## In Progress

- (none)

## Done

- [x] T001 Add a shared Criterion artifact coverage helper and make benchmark
  report capture use it before writing reports.
  - Scope: `src/`, `examples/`
  - Validation:
    - `cargo test`
    - `cargo check --benches`

- [x] T002 Add deterministic verification for both complete and incomplete
  artifact coverage, and ensure the failure path reports missing benchmark ids
  with rerun guidance.
  - Scope: `src/`, `tests/`
  - Validation:
    - `cargo test`
