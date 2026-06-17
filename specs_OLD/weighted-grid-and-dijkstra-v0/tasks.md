# Tasks

## Ready

- (none)

## In Progress

- (none)

## Done

- [x] T001 Add weighted traversal-cost support to the core grid and path
  contracts while preserving existing uniform-cost behavior.
  - Validation:
    - `cargo test`
    - `cargo check --benches`

- [x] T002 Implement `Dijkstra` as the first weighted shortest-path algorithm
  and expose it through the crate public API.
  - Validation:
    - `cargo test`

- [x] T003 Add deterministic weighted executable fixtures and verify that
  `Dijkstra` passes both weighted toy cases and the current uniform correctness
  pack.
  - Validation:
    - `cargo test`
