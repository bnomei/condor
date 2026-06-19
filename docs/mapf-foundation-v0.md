# MAPF Foundation v0

`condor::mapf` defines the first solver-independent multi-agent pathfinding
foundation for static 4-way grids.

## Rust surface

Use:

- `condor::MapfAgent`
- `condor::MapfProblem`
- `condor::MapfPlan`
- `condor::MapfConflict`
- `condor::MapfObjective`
- `condor::MapfPlanMetrics`
- `condor::MapfValidationReport`
- `condor::MapfFixturePack`
- `condor::load_mapf_fixture_pack()`

The fixture pack lives at `fixtures/mapf_fixture_pack_v0.toml` and contains
Condor-owned starter cases only.

## Assumptions

- Agents move on a static `Grid`.
- A timestep transition may wait in the same cell or move one 4-way cardinal
  cell.
- Vertex conflicts report multiple agents occupying one point at the same
  timestep.
- Edge-swap conflicts report two agents traversing the same edge in opposite
  directions during the same timestep transition.
- Validation reports blocked cells, out-of-bounds cells, illegal transitions,
  invalid starts, and invalid goals.

## Objective semantics

`makespan` is the maximum first-arrival timestep across agents. If an agent
never reaches its goal, that agent contributes its last occupied timestep.

`sum_of_costs` counts each agent's moves and waits before first arrival. It
excludes trailing waits after first arrival while the agent remains at the
goal.

## Capture report

```sh
cargo run --example capture_mapf_report
```

The example prints JSON with fixture id, agent count, grid size, validity,
conflict summaries, makespan, sum of costs, and provenance for each starter
fixture.

## Non-goals

This foundation does not implement CBS, ICBS, ECBS, optimal MAPF planning,
lifelong assignment, local avoidance, or third-party MAPF benchmark import. It
does not claim official Moving AI MAPF benchmark parity.
