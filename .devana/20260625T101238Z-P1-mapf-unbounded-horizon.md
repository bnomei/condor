DEVANA-FINDING: v1
Priority: P1 | Confidence: high | Security-sensitive: no | Status: fixed
Location: src/mapf.rs:75-77,479-486,140-148 | Slug: mapf-unbounded-horizon

# MAPF starter planner accepts unbounded horizons causing CPU exhaustion

## Finding

`MapfStarterPlanner::new` accepts any `usize` for `max_timesteps` with no upper bound, despite doc comment calling it a "bounded starter planner." Goal acceptance calls `vertex_available_from(t, goal, max_timesteps)` which iterates `(start_timestep..=max_timestep)`. With `max_timesteps = usize::MAX`, a reachable goal on a small grid triggers an effectively infinite loop.

## Violated Invariant Or Contract

Doc comment at line 73: "Creates a bounded starter planner with an inclusive maximum timestep." Constructor provides no bound enforcement. `reserve_path` and `pad_path_to_horizon` also scale with `max_timesteps`.

## Oracle

`MapfStarterPlanner::plan` should return within practical time for any valid problem when given a reasonable horizon parameter. `vertex_available_from` inclusive range length is `max_timestep - start_timestep + 1`.

## Counterexample

5×5 grid, single agent `(0,0) → (4,4)`, `MapfStarterPlanner::new(usize::MAX).plan(&problem)`. BFS reaches goal at timestep ~8; `vertex_available_from(8, goal, usize::MAX)` iterates ~2⁶⁴ reservation checks.

## Why It Might Matter

Callers passing user-configured or computed horizons without clamping can hang or OOM. `pad_path_to_horizon` with `max_timesteps == usize::MAX` also attempts `resize(usize::MAX + 1, …)` which wraps in release and truncates paths.

## Proof

**Dataflow trace:** `plan` → `plan_agent_path` → goal reached → `vertex_available_from(state.timestep, agent.goal, self.max_timesteps)` → `(start..=usize::MAX).all(...)`.

**Counterexample value:** `max_timesteps = usize::MAX` on any connected problem where BFS finds the goal.

## Counterevidence Checked

`Default for MapfStarterPlanner` uses horizon 64. Tests in `tests/mapf_starter_planner_v0.rs` only use small horizons. No clamp in `new`. Fixture loaders do not feed this constructor.

## Suggested Next Step

Add a documented maximum horizon constant and reject or saturate values above it in `new`. Add a fast-path guard when `max_timesteps` exceeds a practical ceiling.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Initial report written from static source inspection.
- 2026-06-26: fixed. Confirmed `vertex_available_from` (`start..=max_timestep`), `reserve_path` (`0..=max_timesteps`), and `pad_path_to_horizon` (`max_timesteps + 1`) all scale with the unbounded constructor argument; `usize::MAX` causes ~2^64 iteration and an overflowing resize. Added documented ceiling `MapfStarterPlanner::MAX_TIMESTEPS = 1 << 20` and saturate the constructor argument to it in `new` (kept `const fn`). Added regression test `starter_planner_saturates_unbounded_horizon` (passes) verifying `new(usize::MAX)` clamps and plans promptly.

DEVANA-KEY: src/mapf.rs:75-77,479-486,140-148 | P1 | mapf-unbounded-horizon
DEVANA-SUMMARY: Status=fixed | P1 high src/mapf.rs:75-77 - MAPF planner advertises bounded horizons but accepts usize::MAX, causing unbounded iteration on goal acceptance and path padding.