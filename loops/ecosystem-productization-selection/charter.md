# Loop Charter -- ecosystem-productization-selection

## Objective

Narrow the broader ecosystem/productization branch below family level after the
landed `solver-portfolio-api-v0` and `solver-portfolio-integration-guide-v0`
packets.

## Mutable surfaces

- `docs/`
- `specs/`
- `loops/ecosystem-productization-selection/`
- `loops/grand-plan-integration/`

## Fixed surfaces

- `src/`
- `tests/`
- `examples/`
- algorithm implementations and public solver semantics

## Evaluator and success metric

- Evaluator: repo-grounded control-plane review against `README.md`,
  `docs/grand-plan-v1.md`, `docs/pathfinding-program.md`, `specs/index.md`,
  `specs/_handoff.md`, and `loops/_handoff.md`
- Success metric: emit exactly one concrete ecosystem/productization spec whose
  boundary is below family level and user-facing

## Baseline source

- `grand-plan-integration/C028` blocked after broad re-evaluation

## Keep / revert rule

- Keep only if one concrete bounded ecosystem/productization packet is
  justified by repository evidence
- Otherwise record `blocked`

## Promotion gate

- Emit a spec only if the packet reuses landed solver portfolio surfaces and
  remains bounded to user-facing ecosystem/productization work

## Stop conditions

- Stop after one bounded selection cycle
- Stop immediately if only family-level packets remain

## Resource locks

- none
