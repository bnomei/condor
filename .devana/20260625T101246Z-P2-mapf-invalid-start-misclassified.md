DEVANA-FINDING: v1
Priority: P2 | Confidence: high | Security-sensitive: no | Status: fixed
Location: src/mapf.rs:91-98,126-127 | Slug: mapf-invalid-start-misclassified

# MAPF planner reports NoPathWithinHorizon for blocked start or goal

## Finding

`plan_agent_path` returns `None` when `!grid.is_walkable(agent.start)` or `!grid.is_walkable(agent.goal)`. `plan` maps any `None` to `MapfStarterPlannerFailure::NoPathWithinHorizon` with the configured `max_timesteps`, conflating invalid placement with horizon exhaustion.

## Violated Invariant Or Contract

Planner failure reasons should match the blocking condition. `MapfProblem::validate_plan` distinguishes `InvalidStart` and `InvalidGoal`; the planner should not report horizon failure for unwalkable endpoints.

## Oracle

Problem with blocked start, walkable goal, horizon 64. Validator would emit `InvalidStart`; planner returns `NoPathWithinHorizon { max_timesteps: 64 }`.

## Counterexample

Agent start on `Cell::Blocked`, goal walkable, `MapfStarterPlanner::new(64).plan(&problem)` → `Failed(NoPathWithinHorizon { agent_id, max_timesteps: 64 })`.

## Why It Might Matter

Consumers may increase horizon or retry planning uselessly. Capture and automation tooling cannot distinguish invalid problems from true horizon limits without re-running validation.

## Proof

**Control-flow trace:** unwalkable start → `plan_agent_path` line 126-127 `return None` → `plan` line 91-98 always maps to `NoPathWithinHorizon`.

**Counterexample value:** blocked start cell, horizon 64.

## Counterevidence Checked

`capture_mapf_report` labels failures from planner enum only. Docs describe bounded no-path failure but do not document invalid-start mapping. `validate_plan` at end catches some issues only after partial planning attempt.

## Suggested Next Step

Return distinct failure variants for invalid start, invalid goal, and start reserved at t=0 before horizon exhaustion.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Initial report written from static source inspection.
- 2026-06-26: fixed. Confirmed `plan_agent_path` returned a bare `None` for unwalkable start, unwalkable goal, and start-reserved-at-t0, all of which `plan` mapped to `NoPathWithinHorizon`. Changed `plan_agent_path` to return `Result<Vec<Point>, MapfStarterPlannerFailure>` and added three distinct variants — `InvalidStart`, `InvalidGoal`, `StartReserved` (each carrying agent_id + point) — alongside the existing `NoPathWithinHorizon`. `plan` now propagates the typed reason. Updated `examples/capture_mapf_report.rs::planner_failure_label` with labels for the new variants. Added regression tests `starter_planner_reports_invalid_start_for_blocked_start_cell` and `..._invalid_goal_...` (pass); existing planner tests and the example still build/pass.

DEVANA-KEY: src/mapf.rs:91-98,126-127 | P2 | mapf-invalid-start-misclassified
DEVANA-SUMMARY: Status=fixed | P2 high src/mapf.rs:91-98 - MAPF starter planner maps unwalkable agent start/goal to NoPathWithinHorizon instead of an invalid-placement failure.