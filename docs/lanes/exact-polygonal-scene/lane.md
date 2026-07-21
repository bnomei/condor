# Exact Polygonal Scene (`VisibilityGraph`) Lane

## Canonical state

- Canonical recommendation remains `VisibilityGraph`.
- Current behavior preserves exactness relative to Condor's floating geometry
  predicates and existing `PolygonPathfinder` contract.

## Retained research direction

1. indexed lazy reflex-visibility A*
2. prepared tangent graph with endpoint overlay
3. incumbent hybrid (TFS upper bound + exact proof search)

## Retained failed-attempt records

- **Interpreting low `visited_nodes` as sufficient performance evidence**:
  retained as rejected decision criterion; lane data shows node counts do not
  reliably predict runtime across algorithm families.

## Evidence references

- polygon stress/capture artifacts under `artifacts/benchmark-reports/`
- fixture packs in `fixtures/` used by polygonal tests and captures
