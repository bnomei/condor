# Charter -- replanning-result-surface-selection

## Objective

Narrow the remaining replanning rebundling branch to exactly one concrete
shared-result-surface descendant below family-level rebundling.

## Kind

- explore

## Mutable surfaces

- `loops/replanning-result-surface-selection/`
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

- Repo-local control-plane evidence only: `docs/grand-plan-v1.md`,
  `specs/index.md`, `specs/_handoff.md`, `loops/_handoff.md`, and prior
  replanning loop artifacts.

## Success metric

- Emit exactly one concrete bounded replanning rebundling descendant below the
  landed fixed-goal and moving-goal interpolated surfaces, or block honestly if
  the branch remains family-level.

## Baseline source

- `grand-plan-integration/C022` is blocked.
- Practical-navmesh is parked at broader post-demotion family buckets.
- Replanning remains the other unresolved branch and now needs one narrower
  rebundling slice.

## Keep/revert rule

- Keep only if the selected packet boundary is narrower than a family bucket
  and grounded by already-landed interpolated replanning surface reuse.
- Revert to `blocked` if the branch still collapses to broader rebundling.

## Promotion gate

- Emit a spec only when exactly one concrete descendant name, invariant
  boundary, and immediate first task are honest from repo evidence.

## Stop conditions

- Stop after one bounded cycle.
- Stop immediately on `emit-spec` or truthful `blocked`.

## Resource locks

- none

## Emit-spec-if

- The branch narrows to one concrete shared interpolated result-surface/helper
  descendant that unifies landed path, partial-path, and fallback handling
  across fixed-goal and moving-goal lanes without changing search semantics.
