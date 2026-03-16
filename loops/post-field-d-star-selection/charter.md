# Charter -- post-field-d-star-selection

## Objective

Determine whether one concrete bounded replanning descendant can be emitted
honestly after `field-d-star-v0` lands.

## Mutable surfaces

- `docs/`
- `specs/`
- `loops/post-field-d-star-selection/`

## Fixed surfaces

- current landed interpolated replanning contract
- current integer replanning contract
- current interpolated trace-pack and report shape

## Evaluator and success metric

- repo-grounded control-plane narrowing
- success means exactly one concrete descendant can be emitted without
  redesigning the current contracts again

## Baseline source

- `docs/grand-plan-v1.md`
- `specs/field-d-star-v0/`
- `specs/index.md`
- `specs/_handoff.md`
- `loops/_handoff.md`

## Keep/revert rule

- keep only if one concrete bounded descendant is emitted
- block if the remaining options are still family-level buckets

## Promotion gate

Emit a spec only if one concrete post-`FieldDStar` descendant is narrow enough
that requirements, design, and tasks can be written without inventing new
contract or family surfaces.

## Stop conditions

- emit one spec
- or close blocked with an explicit family-level reason

## Resource locks

- none

## Emit-spec-if rules

- emit only one concrete descendant
- do not emit moving-goal, partial-path, or rebundling family packets unless
  one bounded slice is justified by repository evidence
