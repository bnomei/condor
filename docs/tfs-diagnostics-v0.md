# TFS Diagnostics v0

Instrumentation surface for **G-CONT-ORIG** (Topological Fracture Search).

## API

```rust
use condor::{PolygonSearchRequest, TopologicalFractureSearch};

let inspection = TopologicalFractureSearch.inspect(&scene, request);
let _path = inspection.result;
let d = inspection.diagnostics;
// d.fractures, d.children_generated, d.children_admitted,
// d.max_anchors, d.max_taut_len, d.peak_frontier_len, d.memory_proxy
```

Default [`PolygonPathfinder::search`](crate::PolygonPathfinder) stays lean and
does not collect these counters.

## Memory proxy

`memory_proxy = peak_frontier_len + visited_path_keys` (node-count proxy, not
allocated bytes). Use it only for relative keep/revert comparisons on the same
pack.

## Policy

Use stress-pack path-cost identity for correctness. Do not use seeded Criterion
slopes for latency keep/revert. Prefer `inspect` expansion counters for
engineering decisions until wall-clock Criterion stress capture is promoted.
