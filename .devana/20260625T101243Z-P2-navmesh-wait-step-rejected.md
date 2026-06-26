DEVANA-FINDING: v1
Priority: P2 | Confidence: high | Security-sensitive: no | Status: fixed
Location: src/navmesh/mod.rs:342-345 | Slug: navmesh-wait-step-rejected

# Navmesh path_is_walkable rejects zero-length consecutive vertices

## Finding

`Navmesh::path_is_walkable` returns false when consecutive path vertices are equal (`points_equal(pair[0], pair[1])`), even though `segment_is_walkable(p, p)` returns true for a covered point. Grid `path_is_walkable` explicitly allows `start == end` via `segment_is_walkable`.

## Violated Invariant Or Contract

If `segment_is_walkable(p, p)` is true, a path containing `[…, p, p, …]` should be walkable (zero-length wait step). Navmesh exact-path oracle validation and TA*/Polyanya `path_is_walkable` gates contradict `segment_is_walkable` for duplicate consecutive points.

## Oracle

`src/grid/mod.rs:180-183` allows degenerate segments. `validate_exact_path_oracle` requires witness paths with `len >= 2`; `[start, start]` when `start == goal` is a valid zero-cost wait.

## Counterexample

Valid single-cell navmesh, point `p` inside cell. `segment_is_walkable(p, p)` → true. `path_is_walkable(&[p, p])` → false at line 343. Blocks oracle witnesses and external callers using wait steps.

## Why It Might Matter

Pathfinders that validate pulled strings via `path_is_walkable` can false-negative on otherwise valid degenerate segments. Inconsistent with grid semantics in the same library.

## Proof

**Contract mismatch:** `segment_is_walkable` allows `start == end` when endpoints are walkable; `path_is_walkable` explicitly rejects equal consecutive pairs before calling `segment_is_walkable`.

**Counterexample value:** `path = [p, p]` where `p` is inside a valid cell.

## Counterevidence Checked

`pull_string` dedupes consecutive points in funnel output, so internal TA* paths may avoid this shape. External oracle validation and callers supplying explicit wait steps still hit the rejection. Single-point path `[p]` is handled separately and returns true.

## Suggested Next Step

Treat equal consecutive pairs like grid: return `segment_is_walkable(p, p)` instead of hard false.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Initial report written from static source inspection.
- 2026-06-26: fixed. Confirmed `path_is_walkable` short-circuited to false on `points_equal(pair[0], pair[1])` before calling `segment_is_walkable`, contradicting `segment_is_walkable(p, p)` (which returns true for a covered point) and grid `path_is_walkable` semantics. Removed the `points_equal` guard so equal consecutive vertices defer to `segment_is_walkable`. Verified the downstream portal-transition loop uses `endpoint_probe_cells` (interpolate + locate_cells), which is safe on degenerate segments. Added regression test `path_is_walkable_accepts_zero_length_wait_step` covering `[p, p]` and a wait step inside a longer path (passes).

DEVANA-KEY: src/navmesh/mod.rs:342-345 | P2 | navmesh-wait-step-rejected
DEVANA-SUMMARY: Status=fixed | P2 high src/navmesh/mod.rs:342-345 - Navmesh path_is_walkable rejects duplicate consecutive vertices despite segment_is_walkable accepting zero-length wait steps.