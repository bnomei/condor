# Dynamic Grid Replanning Lane

## Canonical state

- Public entrypoint is `DStarLite` via `GridReplanner`.
- Current implementation remains an LPA*-lineage baseline and is useful, but
  the lane remains active for exact incremental improvements.

## Active candidates

- `C001-exact-integer-core`: exact integer labels + generation-aware frontier +
  certified fast paths.
- `C002-damage-adaptive-portfolio`: deterministic policy between incremental
  repair and restart exact search.

## Core gates

- `correctness/exact-cost-parity`: matches restart A* on outcome and cost.
- `contract/update-prefix-parity`: preserves update-order observable behavior.
- `performance/story-traces-improvement`: improves declared anti-thesis trace
  families without regressing thesis families beyond declared bounds.

## Retained failed-attempt records

- **Cold restart on `NoPath` as default fallback**: retained as rejected
  operational policy because it discards converged incremental state and hides
  repair behavior.

## Evidence references

- `artifacts/benchmark-reports/replan-story-pack-v0.json`
- `fixtures/replan_trace_pack_v0.toml`
