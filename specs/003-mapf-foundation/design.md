# Design: 003-mapf-foundation

## Objective

Add Condor's first MAPF foundation: problem model, validation semantics, starter fixtures, validation/report capture, a bounded deterministic starter planner, and conservative public evidence. This is not a CBS/ICBS/ECBS or optimal MAPF implementation.

## Scope

In scope:
- public MAPF model and validation types
- Condor-owned starter fixtures
- validation tests
- deterministic fixed-order reservation-table starter planner
- capture/report example
- docs that fix assumptions and non-goals
- optional scorecard/readiness rows

Out of scope:
- CBS, ICBS, ECBS, optimal MAPF planning, lifelong assignment, local avoidance
- third-party MAPF benchmark import
- performance ranking

## Current-State Facts

- `src/lib.rs` has no current MAPF module or exports.
- `src/grid/mod.rs:11`, `src/grid/mod.rs:93`, `src/grid/mod.rs:107`, and `src/grid/mod.rs:143` provide static 4-way grid primitives.
- Existing single-agent `Path` does not encode waits, agent ids, or time horizons.
- `src/benchmark_scenario_pack.rs:32` provides manifest-pack precedent.
- `src/community_benchmark_atlas.rs:46` provides provenance-field precedent.

## Architecture

Add `src/mapf.rs` with public types for agents, problems, plans, conflicts, objectives, metrics, validation reports, fixture packs, and fixture loading. Validation is deterministic and solver-independent.

The fixture pack uses Condor-owned scenarios. It can include provenance text that says the cases are MAPF-style starter fixtures, not official third-party benchmark imports.

After validation lands, add a fixed-order reservation-table starter planner. It plans agents in deterministic order, uses existing single-agent grid search where practical, reserves occupied vertices and edge transitions, allows bounded waits within an explicit finite horizon, and returns explicit failure when it cannot produce a valid plan. Planner output is a normal `MapfPlan` and must pass the same validator before being reported as solved.

## Semantics

- Legal transitions are waits or 4-way cardinal moves on walkable cells.
- Vertex conflicts occur when multiple agents occupy one point at one timestep.
- Edge-swap conflicts occur when two agents traverse the same edge in opposite directions during the same timestep transition.
- Makespan is the maximum first-arrival timestep across agents, or last occupied timestep when an agent never reaches the goal.
- Sum of costs counts moves and waits before first arrival, excluding trailing waits after an agent first reaches its goal and remains there.

## Traceability

| Requirement | Task(s) | Validation | Risk/Open Decision |
| --- | --- | --- | --- |
| R001 | T001 | `cargo test --test mapf_foundation_v0` | None |
| R002 | T001 | `cargo test --test mapf_foundation_v0` | None |
| R003 | T001 | `cargo test --test mapf_foundation_v0` | None |
| R004 | T001 | `cargo test --test mapf_foundation_v0` | None |
| R005 | T001, T003 | `cargo run --example capture_mapf_report` | None |
| R006 | T002 | `cargo test --test mapf_starter_planner_v0` | None |
| R007 | T002 | `cargo test --test mapf_starter_planner_v0` | None |
| R008 | T003 | `cargo run --example capture_mapf_report`; optional scorecard/stability tests | None |
| R009 | T001, T002, T003 | code review against scope | CBS/ICBS/ECBS and import work deferred |

## Validation Plan

- `cargo test --test mapf_foundation_v0`
- `cargo test --test mapf_starter_planner_v0`
- `cargo run --example capture_mapf_report`
- `cargo test --test benchmark_scorecard_v0`
- `cargo test --test stability_matrix_v0`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
