# Any-angle grid geometry v0

This document freezes the independent correctness contract for Condor's any-angle
grid lane (`AnyAnglePathfinder`). It is the semantic authority for the
crate-private corner-visibility oracle in `src/algorithms/any_angle_visibility_graph.rs`
and the geometry kernel in `src/any_angle_geometry.rs`.

The production line-of-sight helper [`has_line_of_sight`](crate::any_angle::has_line_of_sight)
is **not** this contract's validator. Differential tests may compare the two,
but oracle legality, fixture witnesses, and exact-cost certificates use the
independent kernel only.

## 1. Domain

- The world is the closed axis-aligned rectangle
  `[0, width] × [0, height]` in continuous grid coordinates.
- Each grid cell `(cx, cy)` for `0 <= cx < width` and `0 <= cy < height` is the
  closed unit square `[cx, cx + 1] × [cy, cy + 1]`.
- A **blocked cell** removes its **open interior**
  `(cx, cx + 1) × (cy, cy + 1)` from free space.
- Blocked-cell **edges and vertices remain traversable** as boundary contact.
- Out-of-bounds points are never free space.

Free space is therefore the closed world rectangle minus blocked-cell interiors.

## 2. Paths and endpoints

- A path is a piecewise-linear polyline.
- v0 requests use **integer grid vertices**: coordinates `(vx, vy)` with
  `vx ∈ {0,…,width}` and `vy ∈ {0,…,height}`.
- A coordinate is a legal grid vertex when it is finite, non-negative, within
  `1e-9` of an integer, and inside the inclusive vertex bounds above. Accepted
  near-integer coordinates are canonicalized to their rounded grid vertex before
  search and endpoint-equality checks.
- Invalid start or invalid goal are explicit contract errors, distinct from
  reachable no-path outcomes.
- Path cost is the sum of Euclidean lengths of consecutive vertices.
- Multiple equal-cost polylines are valid (Level B fixtures).

## 3. Segment legality (independent kernel)

A segment between two grid vertices is **legal** when all of the following hold.

### 3.1 Blocked interiors

The open segment must not intersect the open interior of any blocked cell. Touching
a blocked cell edge or corner is allowed.

The kernel decides interior crossing with integer supercover cell enumeration and
open-rectangle intersection tests. Orientation and pinch decisions use integer
cell occupancy; floating point is reserved for distances and tolerances.

### 3.2 Boundary following

A segment may run along a blocked-cell boundary (including world edges) because
boundary points are not interior points. Axis-aligned interior pinch checks are
suppressed on vertices where the segment is following the shared boundary of two
blocked cells on the same row or column; legality therefore does not depend on
whether that boundary vertex appears as an explicit waypoint.

### 3.3 Single-corner touch

A segment may touch a blocked corner (a grid vertex where blocked and open cells
meet) without entering a blocked interior.

### 3.4 Forbidden opposite-blocked pinch

A segment may **not** pass through a grid vertex at which the two cells on
diagonally opposite sides of the segment are both blocked. Concretely, at
integer vertex `(vx, vy)` with quadrant occupancy

```text
NW = cell(vx - 1, vy - 1)
NE = cell(vx,     vy - 1)
SW = cell(vx - 1, vy)
SE = cell(vx,     vy)
```

the segment must not pass through `(vx, vy)` on its relative interior when:

- `(NW && SE) || (NE && SW)` for oblique segments, or
- `SW && SE` for horizontal segments, or
- `SW && NW` for vertical segments.

This preserves the current no-corner-passage intent without reusing the
production Bresenham scanner as the oracle predicate.

### 3.5 Endpoint note

Pinch checks apply only to relative interior vertices of a segment. Segment
endpoints are governed by endpoint validity, not pinch rejection.

## 4. Endpoint validity

v0 matches the public Theta* vertex policy:

- finite, non-negative, grid-aligned coordinates within inclusive vertex bounds;
- no additional walkability filter beyond the bounds check.

Unreachable but valid endpoints return explicit no-path results. Under the
current v0 boundary-following rules, exhaustive 2×2 mask testing has not found
any valid vertex pair that is oracle-disconnected; `expected_found = false`
fixtures remain reserved for future contract tightening or larger adversarial
maps.

## 5. Floating comparison policy

Scale-aware equality for derived `f64` values:

```text
approximately_equal(a, b) = |a - b| <= 1e-12 * max(1, |a|, |b|)
```

Use this for optimal-cost certificates, witness readback, and oracle-vs-candidate
comparisons. Do **not** use a single absolute `1e-9` for every expression.

Heap ordering and graph keys remain total orders on raw `f64` distances;
tolerances belong in stale detection and final certificates only.

## 6. Corner-visibility oracle graph

The v0 exact oracle builds a conservative visibility graph:

1. Extract blocked-cell-union boundary edges (emit a cell side only when the
   neighbor across that side is open or outside the grid).
2. Classify each grid vertex with its local `2×2` occupancy mask.
3. Retain convex free-space turning corners and pinch-class vertices. Pinch
   vertices remain in the candidate set but edges through forbidden pinch
   geometry are rejected by the independent segment predicate.
4. Add every in-bounds grid vertex until corner-only optimality is proven
   (§8).
5. Add source and goal.
6. Connect every pair with a legal segment (initial implementation: all pairs).
7. Run deterministic Dijkstra with Euclidean weights and reconstruct by
   predecessor tie-breaking on lower node index.

Differential tests compare this oracle against
`AnyAngleSamplingReferenceOracle`, which uses grid DDA traversal for blocked
interiors plus the same pinch rules but does not share the bbox/rectangle-clipping
implementation.

Correctness fixtures may set `production_no_path = true` on **reachable** scenarios
to record that production Theta* reports no path while the oracle finds one.
Unreachable scenarios use `expected_found = false` without that flag.

When geometry is ambiguous, the oracle retains candidates or rejects a claimed
optimum; it never optimistically prunes.

## 7. Relationship to public solvers

- [`Anya`](crate::Anya) runs a row-interval candidate under an exact
  corner-visibility supervisor; [`ThetaStar`](crate::ThetaStar) remains a
  vertex-based any-angle baseline.
- The checked-in any-angle benchmark scorecard records coverage and timing; it is
  **not** proof of global Euclidean optimality.
- Promotion of a faster solver requires beating a real interval solver on held-out
  corpora with zero correctness regressions against this oracle.

## 8. Proof obligations (open)

- Tightening proof that every shortest domain path bends only at retained
  union-boundary corners (corner-visibility graph optimality).
- Full agreement classification between the independent kernel and
  `has_line_of_sight` on all integer vertex pairs (currently tested, not formally
  proven).
- Robustness beyond the tested integer-grid v0 domain.
