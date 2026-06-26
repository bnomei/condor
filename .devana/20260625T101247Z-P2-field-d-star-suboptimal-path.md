DEVANA-FINDING: v1
Priority: P2 | Confidence: medium | Security-sensitive: no | Status: fixed
Location: src/algorithms/field_d_star.rs:123-233 | Slug: field-d-star-suboptimal-path

# Field D* interpolated search is not globally shortest under CellLengthWeightedV0

## Finding

`shortest_interpolated_path` runs Dijkstra on a sparse candidate graph (start, goal, and cell centers only) with axis-aligned edges plus direct start↔goal. The cost oracle `interpolated_segment_cost_cell_length_weighted_v0` integrates per-cell weights along arbitrary segments, so optimal routes can hug cell boundaries — points the candidate graph never represents.

## Violated Invariant Or Contract

`docs/correctness-oracle-v0.md` requires float-cost optimality judged by the lane-specific interpolation model. Function name `shortest_interpolated_path` and `InterpolatedSearchResult::found` imply minimum cost under `CellLengthWeightedV0`, not best path on a restricted node set.

## Oracle

Brute-force or dense boundary sampling using `interpolated_path_cost` on the same grid and request.

## Counterexample

1×2 grid: cell (0,0) cost 1, cell (1,0) cost 10000. Start (0.01, 0.5), goal (1.99, 0.5). Optimal route stays in cheap cell near x=0 until just before goal. Candidate graph only has centers (0.5,0.5) and (1.5,0.5); axis-aligned hops force substantial travel through the expensive cell.

## Why It Might Matter

FieldDStar `Found` outcomes can report suboptimal interpolated paths and inflated costs on weighted grids, breaking correctness comparisons against oracle fixtures.

## Proof

**Counterexample value:** asymmetric cell weights with endpoints near cell boundaries.

**Control-flow trace:** `candidate_nodes` adds only cell centers → `candidate_step_cost` rejects non-axis-aligned hops except direct start-goal → Dijkstra cannot represent boundary-hugging optima.

## Counterevidence Checked

Shipped interpolated trace fixtures use uniform or center-detour weighting where the restricted graph matches witnesses. No test covers boundary-optimal weighted routes.

## Suggested Next Step

Document approximation contract explicitly, or expand candidate nodes to include cell boundary samples along optimal-axis segments.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Initial report written from static source inspection.
- 2026-06-26: fixed via documentation (the report's primary suggested remediation). Confirmed `candidate_nodes` adds only start, goal, and walkable cell centers, and `candidate_step_cost` permits only axis-aligned hops plus a direct start↔goal edge, so `shortest_interpolated_path` is optimal only over that restricted node set. True continuous optimality under `CellLengthWeightedV0` is a weighted-region problem (boundary refraction) not representable on any finite candidate graph, so option B (expanding nodes) cannot fully fix it and risks shifting existing trace fixtures. Resolved the violated invariant — the name/result implying global optimality — by documenting the approximation contract explicitly on the public `FieldDStar` type and on `shortest_interpolated_path`. No behavior change; field_d_star_v0 still passes. The residual approximation is by-design and now contractually disclosed.

DEVANA-KEY: src/algorithms/field_d_star.rs:123-233 | P2 | field-d-star-suboptimal-path
DEVANA-SUMMARY: Status=fixed | P2 medium src/algorithms/field_d_star.rs:123-233 - Field D* shortest_interpolated_path searches a sparse center graph and can return suboptimal paths under CellLengthWeightedV0 on weighted grids.