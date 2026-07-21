# Lane-to-Implementation Stub Map

These stubs are co-located with production algorithms in `src/algorithms/` and
compiled only when the single feature toggle is enabled:

- `experimental-lane-stubs`

## Mapping

| Lane | Candidate | Stub file |
| --- | --- | --- |
| `static-unweighted-grid` | bounded A* escape | `src/algorithms/astar_bounded.rs` |
| `weighted-grid` | index-hotpath exact weighted search | `src/algorithms/dijkstra_index_hotpath.rs` |
| `dynamic-grid-replanning` | exact integer incremental core | `src/algorithms/dstar_lite_exact_integer_core.rs` |
| `any-angle-grid` | successor-complete row-interval search | `src/algorithms/anya_row_interval_v2.rs` |
| `exact-polygonal-scene` | indexed lazy reflex-visibility A* | `src/algorithms/visibility_graph_lazy_indexed.rs` |
| `repeated-polygonal-fixed-source` | prepared geometry kernel | `src/algorithms/continuous_map_prepared_geometry_kernel.rs` |
| `exact-navmesh-routing` | prepared portal-corner graph | `src/algorithms/tra_star_portal_corner_graph.rs` |
| `interpolated-dynamic-replanning` | incremental stencil repair | `src/algorithms/field_d_star_incremental_stencil.rs` |

## Toggle behavior

- Off by default (normal builds and public surface unchanged)
- On when explicit experiment work is needed
