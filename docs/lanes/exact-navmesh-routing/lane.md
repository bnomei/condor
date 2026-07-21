# Exact Navmesh Routing Lane

## Canonical state

- Canonical entrypoint remains `TRAStarBuilder`.
- Current implementation is practical and deterministic, but global Euclidean
  optimality proof is still an active lane objective.

## Active candidates

- `C000-navmesh-oracle-pack`: discriminator corpus + independent oracle.
- `C001-portal-corner-graph`: prepared portal-corner visibility graph with
  exact differential validation.
- `C002-portal-interval-search`: rooted portal-interval exact search.

## Core gates

- `correctness/oracle-differential-zero`
- `contract/navmesh-path-walkable-parity`
- `performance/repeated-query-break-even-declared`

## Retained failed-attempt records

- **Midpoint cache-policy proliferation as primary optimization path**: retained
  as rejected prioritization for exactness promotion; cache policy variation
  alone does not close global-proof gaps.

## Evidence references

- navmesh exact discriminator packs and tests
- navmesh benchmark/capture reports in `artifacts/benchmark-reports/`
