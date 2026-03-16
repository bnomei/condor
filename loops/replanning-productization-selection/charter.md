# Loop Charter -- replanning-productization-selection

## Objective

Narrow the broader replanning branch below family level after the landed
fixed-goal, moving-goal, partial-path, fallback, and shared-result-surface
packets.

## Mutable surfaces

- `docs/`
- `specs/`
- `loops/replanning-productization-selection/`
- `loops/grand-plan-integration/`

## Fixed surfaces

- algorithm implementations
- core replanning semantics
- practical-navmesh and ecosystem branches

## Evaluator and success metric

- Evaluator: repo-grounded control-plane review against `docs/grand-plan-v1.md`,
  `docs/benchmark-harness-v0.md`, `docs/correctness-oracle-v0.md`,
  `docs/pathfinding-program.md`, `specs/index.md`, `specs/_handoff.md`, and
  `loops/_handoff.md`
- Success metric: emit exactly one concrete replanning packet whose boundary is
  below family level and consolidates current landed replanning surfaces

## Baseline source

- `grand-plan-integration/C030` blocked with replanning chosen as the next
  branch to narrow

## Keep / revert rule

- Keep only if one concrete bounded replanning packet is justified by
  repository evidence
- Otherwise record `blocked`

## Promotion gate

- Emit a spec only if the packet reuses landed replanning surfaces, report
  capture paths, and canonical artifacts without rewriting solver algorithms

## Stop conditions

- Stop after one bounded selection cycle
- Stop immediately if only family-level replanning packets remain

## Resource locks

- none
