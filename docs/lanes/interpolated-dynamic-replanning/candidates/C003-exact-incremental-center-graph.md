# C003: Exact Incremental Center-Graph Engine

## Hypothesis

An exact incremental engine for current center-graph semantics can provide a
migration-safe baseline and oracle for stencil candidate work.

## Promotion obligations

- exact parity with declared center-graph contract
- preserved fallback/partial semantics
- measurable update-locality improvements over cold recompute
