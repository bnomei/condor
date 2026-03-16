# Charter -- post-fixed-admission-threshold-selection

## Objective

Narrow the remaining post-`tra-star-waypoint-database-fixed-admission-threshold-v0`
practical-navmesh branch to exactly one concrete reuse-first descendant below
family-level policy buckets.

## Kind

- explore

## Mutable surfaces

- `loops/post-fixed-admission-threshold-selection/`
- `specs/index.md` (emit-spec only)
- `specs/_handoff.md`
- `loops/_handoff.md`
- `docs/grand-plan-v1.md` (emit-spec + rerank-change only)
- `specs/` (exactly one new `specs/<id>/` on emit-spec)

## Fixed surfaces

- `src/`
- `tests/`
- `examples/`
- `benches/`
- existing landed spec directories except one new emitted spec

## Evaluator

- Repo-local control-plane evidence only: `docs/grand-plan-v1.md`, `specs/index.md`,
  `specs/_handoff.md`, `loops/_handoff.md`, and prior practical-navmesh loop artifacts.

## Success metric

- Emit exactly one concrete bounded descendant below the fixed-admission-threshold packet, or block honestly if the branch remains family-level.

## Baseline source

- `tra-star-waypoint-database-fixed-admission-threshold-v0` is landed.
- `grand-plan-integration/C020` is blocked on one unresolved post-threshold practical-navmesh selection gap.

## Keep/revert rule

- Keep only if the selected packet boundary is narrower than a family bucket and grounded by landed practical-navmesh substrate reuse.
- Revert to `blocked` if the branch still collapses to broader policy families.

## Promotion gate

- Emit a spec only when exactly one concrete descendant name, invariant boundary, and immediate first task are honest from repo evidence.

## Stop conditions

- Stop after one bounded cycle.
- Stop immediately on `emit-spec` or truthful `blocked`.

## Resource locks

- none

## Emit-spec-if

- The branch narrows to one concrete fixed-promotion-rule descendant on the landed thresholded cache substrate without reopening broader policy-family questions.
