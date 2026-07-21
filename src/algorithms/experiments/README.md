# Experimental implementation stubs

This directory pairs lane planning docs with concrete code-file stubs so the
next implementation step is always obvious.

These files are intentionally not wired into the public API yet.

## Lane-to-stub map

| Lane | Candidate | Next file to flesh out |
| --- | --- | --- |
| `static-unweighted-grid` | bounded A* escape | `src/algorithms/experiments/astar_bounded.rs` |
| `weighted-grid` | index-hotpath exact weighted search | `src/algorithms/experiments/dijkstra_index_hotpath.rs` |
| `dynamic-grid-replanning` | exact integer incremental core | `src/algorithms/experiments/dstar_lite_exact_integer_core.rs` |
| `any-angle-grid` | successor-complete row-interval search | `src/algorithms/experiments/anya_row_interval_v2.rs` |
| `exact-polygonal-scene` | indexed lazy reflex-visibility A* | `src/algorithms/experiments/visibility_graph_lazy_indexed.rs` |
| `repeated-polygonal-fixed-source` | prepared geometry kernel | `src/algorithms/experiments/continuous_map_prepared_geometry_kernel.rs` |
| `exact-navmesh-routing` | prepared portal-corner graph | `src/algorithms/experiments/tra_star_portal_corner_graph.rs` |
| `interpolated-dynamic-replanning` | incremental stencil repair | `src/algorithms/experiments/field_d_star_incremental_stencil.rs` |

## Usage

When you pick the next candidate to implement, start by fleshing out the mapped
stub file and keep the associated lane candidate doc in `docs/lanes/*` in sync.
