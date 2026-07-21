# Lane-to-Implementation Stub Map

These stubs live in the private workspace crate
`experiments/condor-experiments/src/`.

## Mapping

| Lane | Candidate | Stub file |
| --- | --- | --- |
| `static-unweighted-grid` | bounded A* escape | `experiments/condor-experiments/src/astar_bounded.rs` |
| `weighted-grid` | index-hotpath exact weighted search | `experiments/condor-experiments/src/dijkstra_index_hotpath.rs` |
| `dynamic-grid-replanning` | exact integer incremental core | `experiments/condor-experiments/src/dstar_lite_exact_integer_core.rs` |
| `any-angle-grid` | successor-complete row-interval search | `experiments/condor-experiments/src/anya_row_interval_v2.rs` |
| `exact-polygonal-scene` | indexed lazy reflex-visibility A* | `experiments/condor-experiments/src/visibility_graph_lazy_indexed.rs` |
| `repeated-polygonal-fixed-source` | prepared geometry kernel | `experiments/condor-experiments/src/continuous_map_prepared_geometry_kernel.rs` |
| `exact-navmesh-routing` | prepared portal-corner graph | `experiments/condor-experiments/src/tra_star_portal_corner_graph.rs` |
| `interpolated-dynamic-replanning` | incremental stencil repair | `experiments/condor-experiments/src/field_d_star_incremental_stencil.rs` |

## Toggle behavior

- Private workspace only (not part of the published runtime surface)
- Enabled by depending on `condor-experiments` in local workspace tooling only
