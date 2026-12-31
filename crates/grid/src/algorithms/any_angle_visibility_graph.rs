//! One-shot Euclidean visibility graphs for [`crate::Anya`] and differential tests.
//!
//! Both oracles include all grid vertices and share endpoint validation,
//! Dijkstra's queue and tie rules, and collinear simplification. They differ
//! in vertex ordering and how they determine which pairs are visible.

use crate::{
    Grid,
    algorithms::any_angle_visibility_graph_kernel::{
        DijkstraSearchStats, VisibilityGraphBuildStats, build_visibility_adjacency,
        elide_collinear_points, elide_collinear_with_predicate, node_index,
        path_endpoints_match_request, reconstruct_path, run_dijkstra, run_dijkstra_complete,
        run_dijkstra_lazy_scalar, run_dijkstra_shadowcast,
    },
    any_angle::geometry::{
        ShadowcastGrid, approximately_equal, canonicalize_grid_vertex, count_boundary_edges,
        is_endpoint_valid, retained_visibility_vertices, sampling_segment_is_legal,
        validated_any_angle_path, vertex_segment_is_legal,
    },
    any_angle::{
        AnyAngleSearchError, AnyAngleSearchRequest, AnyAngleSearchResult, AnyAngleSearchStats,
    },
    search::SearchOutcome,
};
use condor_core::Point2;

/// Build and query counts from [`AnyAngleVisibilityGraphOracle::search_with_diagnostics`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnyAngleOracleDiagnostics {
    /// Exposed unit sides of blocked cells, including those on the grid border.
    pub boundary_edges: usize,
    /// All retained grid vertices, including the query endpoints.
    pub retained_corners: usize,
    /// Unordered vertex pairs considered, including implicit and batched checks.
    pub visibility_checks: usize,
    /// Undirected edges accepted after legality checks.
    pub accepted_edges: usize,
    /// Dijkstra settled-node count for the query.
    pub settled_nodes: usize,
    /// Accepted distance updates, including predecessor changes on ties.
    pub relaxations: usize,
    /// Queue insertions and updates: one for the start and one per relaxation.
    pub pushes: usize,
    /// Superseded entries that a heap with duplicates would have discarded.
    pub stale_pops: usize,
    /// Most vertices queued at once, without superseded entries.
    pub frontier_peak: usize,
    /// Vertices after collinear elision, before final path validation.
    pub path_point_count: usize,
}

impl AnyAngleOracleDiagnostics {
    fn absorb_build(&mut self, stats: VisibilityGraphBuildStats) {
        self.visibility_checks = stats.visibility_checks;
        self.accepted_edges = stats.accepted_undirected_edges;
    }

    fn absorb_search(&mut self, stats: DijkstraSearchStats) {
        self.settled_nodes = stats.settled_nodes;
        self.relaxations = stats.relaxations;
        self.pushes = stats.pushes;
        self.stale_pops = stats.stale_pops;
        self.frontier_peak = stats.frontier_peak;
    }
}

/// One-shot Dijkstra search on the grid-vertex visibility graph used by [`crate::Anya`].
///
/// Open grids need no visibility tests to enumerate neighbors. On obstructed
/// grids, [`Self::search`] computes visibility on demand with shadowcasting
/// for full lattices below 128 cell rows and at most 1,000,000 columns wide.
/// Otherwise it traces individual segments. No adjacency survives the query.
#[derive(Debug, Clone, Copy, Default)]
pub struct AnyAngleVisibilityGraphOracle;

impl AnyAngleVisibilityGraphOracle {
    /// Counts visibility edges and queue operations alongside the search result.
    ///
    /// For distinct endpoints, edge counts cover the entire graph. Shadowcasting
    /// fills missing rows after the search, even on budget exhaustion. The
    /// scalar fallback builds all adjacency lists before the first budget check.
    /// A budget error leaves the Dijkstra counters at zero.
    pub fn search_with_diagnostics(
        &self,
        grid: &Grid,
        request: AnyAngleSearchRequest,
    ) -> (AnyAngleSearchResult, AnyAngleOracleDiagnostics) {
        self.search_impl(grid, request, true)
    }

    /// Searches without materializing adjacency lists. For distinct endpoints,
    /// `visited_nodes` counts settlements through the goal, even if the start
    /// and goal can see each other.
    pub fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> AnyAngleSearchResult {
        self.search_impl(grid, request, false).0
    }

    fn search_impl(
        &self,
        grid: &Grid,
        request: AnyAngleSearchRequest,
        collect_build_diagnostics: bool,
    ) -> (AnyAngleSearchResult, AnyAngleOracleDiagnostics) {
        let Some(start) = canonicalize_grid_vertex(request.start) else {
            return (
                Err(AnyAngleSearchError::InvalidStart {
                    point: request.start,
                }),
                AnyAngleOracleDiagnostics::default(),
            );
        };
        let Some(goal) = canonicalize_grid_vertex(request.goal) else {
            return (
                Err(AnyAngleSearchError::InvalidGoal {
                    point: request.goal,
                }),
                AnyAngleOracleDiagnostics::default(),
            );
        };
        if !is_endpoint_valid(grid, start) {
            return (
                Err(AnyAngleSearchError::InvalidStart {
                    point: request.start,
                }),
                AnyAngleOracleDiagnostics::default(),
            );
        }
        if !is_endpoint_valid(grid, goal) {
            return (
                Err(AnyAngleSearchError::InvalidGoal {
                    point: request.goal,
                }),
                AnyAngleOracleDiagnostics::default(),
            );
        }
        let budget = request.budget;
        let request = AnyAngleSearchRequest::new(start, goal).with_budget(budget);
        let watch = crate::search::BudgetWatch::start(budget);

        if approximately_equal(request.start.x, request.goal.x)
            && approximately_equal(request.start.y, request.goal.y)
        {
            let path = validated_any_angle_path(grid, vec![request.start, request.goal])
                .expect("start equals goal path is non-empty");
            return (
                Ok(SearchOutcome::found(
                    path,
                    AnyAngleSearchStats { visited_nodes: 1 },
                )),
                AnyAngleOracleDiagnostics {
                    path_point_count: 2,
                    ..AnyAngleOracleDiagnostics::default()
                },
            );
        }

        let boundary_edges = count_boundary_edges(grid);
        let nodes = retained_visibility_vertices(grid);
        let mut diagnostics = AnyAngleOracleDiagnostics {
            boundary_edges,
            retained_corners: nodes.len(),
            ..AnyAngleOracleDiagnostics::default()
        };

        let width = grid.width();
        let height = grid.height();
        let stride = height + 1;
        // Approximate deduplication at large coordinates can break the
        // x-major index formula. In that case locate each endpoint by value.
        let exact_lattice = nodes.len() == (width + 1) * stride;
        let start_index = if exact_lattice {
            start.x as usize * stride + start.y as usize
        } else {
            node_index(&nodes, request.start).expect("start node should exist")
        };
        let goal_index = if exact_lattice {
            goal.x as usize * stride + goal.y as usize
        } else {
            node_index(&nodes, request.goal).expect("goal node should exist")
        };

        let mut build_stats = VisibilityGraphBuildStats::default();
        let mut search_stats = DijkstraSearchStats::default();
        let n = nodes.len();
        let search = if boundary_edges == 0 {
            // Border obstacles also contribute boundary edges, so every
            // pair on this grid is visible without a segment test.
            let pairs = n * (n - 1) / 2;
            build_stats.visibility_checks = pairs;
            build_stats.accepted_undirected_edges = pairs;
            if exact_lattice {
                run_dijkstra_complete(
                    width,
                    height,
                    start_index,
                    goal_index,
                    &mut search_stats,
                    &watch,
                    collect_build_diagnostics,
                )
            } else {
                run_dijkstra(
                    n,
                    |i| {
                        let from = nodes[i];
                        nodes
                            .iter()
                            .enumerate()
                            .filter(move |&(j, _)| i != j)
                            .map(move |(j, &to)| (j, from.distance_to(to)))
                    },
                    start_index,
                    goal_index,
                    &mut search_stats,
                    &watch,
                    collect_build_diagnostics,
                )
            }
        } else if exact_lattice && let Some(shadowcast) = ShadowcastGrid::new(grid) {
            run_dijkstra_shadowcast(
                grid,
                &shadowcast,
                width,
                height,
                start_index,
                goal_index,
                &mut build_stats,
                &mut search_stats,
                &watch,
                collect_build_diagnostics,
            )
        } else if !collect_build_diagnostics {
            run_dijkstra_lazy_scalar(
                grid,
                &nodes,
                start_index,
                goal_index,
                &mut search_stats,
                &watch,
                false,
            )
        } else {
            // The lazy search cannot count accepted edges, so test every pair.
            let adjacency =
                build_visibility_adjacency(grid, &nodes, vertex_segment_is_legal, &mut build_stats);
            run_dijkstra(
                n,
                |i| adjacency[i].iter().copied(),
                start_index,
                goal_index,
                &mut search_stats,
                &watch,
                true,
            )
        };
        diagnostics.absorb_build(build_stats);
        let search = match search {
            Ok(outcome) => outcome,
            Err(reason) => {
                return (Err(crate::any_angle::budget_error(reason)), diagnostics);
            }
        };
        diagnostics.absorb_search(search_stats);

        let Some(predecessors) = search else {
            return (
                Ok(SearchOutcome::no_path(AnyAngleSearchStats {
                    visited_nodes: diagnostics.settled_nodes,
                })),
                diagnostics,
            );
        };

        let mut path_points = reconstruct_path(&nodes, &predecessors, goal_index);
        elide_collinear_points(grid, &mut path_points);
        diagnostics.path_point_count = path_points.len();

        let Ok(path) = validated_any_angle_path(grid, path_points) else {
            return (
                Ok(SearchOutcome::no_path(AnyAngleSearchStats {
                    visited_nodes: diagnostics.settled_nodes,
                })),
                diagnostics,
            );
        };
        if !path_endpoints_match_request(&path, request) {
            return (
                Ok(SearchOutcome::no_path(AnyAngleSearchStats {
                    visited_nodes: diagnostics.settled_nodes,
                })),
                diagnostics,
            );
        };
        (
            Ok(SearchOutcome::found(
                path,
                AnyAngleSearchStats {
                    visited_nodes: diagnostics.settled_nodes,
                },
            )),
            diagnostics,
        )
    }
}

/// Differential reference that builds every edge with the cell-by-cell DDA
/// predicate behind [`crate::has_line_of_sight`].
///
/// Its row-major enumeration can select a different equal-cost path from
/// the visibility-graph oracle's `(x, y)` order. The shared queue and tie
/// rules make this a visibility cross-check, not an independent Dijkstra implementation.
#[derive(Debug, Clone, Copy, Default)]
pub struct AnyAngleSamplingReferenceOracle;

impl AnyAngleSamplingReferenceOracle {
    /// Uses the sampling predicate for edges, simplification and validation.
    /// For distinct endpoints, all pairs are tested before the first budget check.
    pub fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> AnyAngleSearchResult {
        run_vertex_graph_oracle(
            grid,
            request,
            sampling_segment_is_legal,
            validated_sampling_any_angle_path,
            elide_collinear_sampling_points,
        )
    }
}

fn run_vertex_graph_oracle(
    grid: &Grid,
    request: AnyAngleSearchRequest,
    segment_legal: fn(&Grid, Point2, Point2) -> bool,
    build_path: fn(&Grid, Vec<Point2>) -> Result<crate::any_angle::AnyAnglePath, ()>,
    elide_collinear: fn(&Grid, &mut Vec<Point2>),
) -> AnyAngleSearchResult {
    let Some(start) = canonicalize_grid_vertex(request.start) else {
        return Err(AnyAngleSearchError::InvalidStart {
            point: request.start,
        });
    };
    let Some(goal) = canonicalize_grid_vertex(request.goal) else {
        return Err(AnyAngleSearchError::InvalidGoal {
            point: request.goal,
        });
    };
    if !is_endpoint_valid(grid, start) {
        return Err(AnyAngleSearchError::InvalidStart {
            point: request.start,
        });
    }
    if !is_endpoint_valid(grid, goal) {
        return Err(AnyAngleSearchError::InvalidGoal {
            point: request.goal,
        });
    }
    let budget = request.budget;
    let request = AnyAngleSearchRequest::new(start, goal).with_budget(budget);
    let watch = crate::search::BudgetWatch::start(budget);

    if approximately_equal(request.start.x, request.goal.x)
        && approximately_equal(request.start.y, request.goal.y)
    {
        let path = build_path(grid, vec![request.start, request.goal])
            .expect("start equals goal path is non-empty");
        return Ok(SearchOutcome::found(
            path,
            AnyAngleSearchStats { visited_nodes: 1 },
        ));
    }

    let mut nodes = Vec::new();
    for vy in 0..=grid.height() {
        for vx in 0..=grid.width() {
            let point = Point2::new(vx as f64, vy as f64);
            if is_endpoint_valid(grid, point) {
                nodes.push(point);
            }
        }
    }

    let mut unused_build_stats = VisibilityGraphBuildStats::default();
    let adjacency =
        build_visibility_adjacency(grid, &nodes, segment_legal, &mut unused_build_stats);

    let start_index = node_index(&nodes, request.start).expect("start node should exist");
    let goal_index = node_index(&nodes, request.goal).expect("goal node should exist");

    let mut search_stats = DijkstraSearchStats::default();
    let search = match run_dijkstra(
        nodes.len(),
        |i| adjacency[i].iter().copied(),
        start_index,
        goal_index,
        &mut search_stats,
        &watch,
        false,
    ) {
        Ok(outcome) => outcome,
        Err(reason) => return Err(crate::any_angle::budget_error(reason)),
    };

    let Some(predecessors) = search else {
        return Ok(SearchOutcome::no_path(AnyAngleSearchStats {
            visited_nodes: search_stats.settled_nodes,
        }));
    };

    let mut path_points = reconstruct_path(&nodes, &predecessors, goal_index);
    elide_collinear(grid, &mut path_points);
    let Ok(path) = build_path(grid, path_points) else {
        return Ok(SearchOutcome::no_path(AnyAngleSearchStats {
            visited_nodes: search_stats.settled_nodes,
        }));
    };
    if !path_endpoints_match_request(&path, request) {
        return Ok(SearchOutcome::no_path(AnyAngleSearchStats {
            visited_nodes: search_stats.settled_nodes,
        }));
    }

    Ok(SearchOutcome::found(
        path,
        AnyAngleSearchStats {
            visited_nodes: search_stats.settled_nodes,
        },
    ))
}

fn validated_sampling_any_angle_path(
    grid: &Grid,
    points: Vec<Point2>,
) -> Result<crate::any_angle::AnyAnglePath, ()> {
    if points.is_empty() {
        return Err(());
    }
    if !crate::any_angle::geometry::validate_sampling_path(grid, &points) {
        return Err(());
    }
    crate::any_angle::AnyAnglePath::from_points(points).map_err(|_| ())
}

fn elide_collinear_sampling_points(grid: &Grid, points: &mut Vec<Point2>) {
    elide_collinear_with_predicate(grid, points, sampling_segment_is_legal);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Grid;

    #[test]
    fn visibility_rows_preserve_every_neighbor_in_order() {
        for (width, height, open) in [
            (7, 3, true),
            (4, 64, false),
            (64, 4, false),
            (65, 4, false),
            (4, 65, false),
            (4, 128, false),
            (4, 129, false),
        ] {
            let mut grid = Grid::new(width, height).unwrap();
            if !open {
                for (x, y) in [
                    (0, 0),
                    (2, 1),
                    (1, height - 2),
                    (2, height - 1),
                    (width - 1, 2),
                ] {
                    grid.set_cell(crate::Point::new(x, y), crate::Cell::Blocked)
                        .unwrap();
                }
            }
            let boundary_edges = crate::any_angle::geometry::extract_boundary_edges(&grid).len();
            assert_eq!(count_boundary_edges(&grid), boundary_edges);
            let nodes = retained_visibility_vertices(&grid);
            let mut expected = VisibilityGraphBuildStats::default();
            let scalar = build_visibility_adjacency(
                &grid,
                &nodes,
                crate::any_angle::geometry::segment_is_legal,
                &mut expected,
            );
            let mut actual = VisibilityGraphBuildStats::default();
            let graph = crate::algorithms::any_angle_visibility_graph_kernel::build_corner_csr(
                &grid,
                &nodes,
                boundary_edges,
                &mut actual,
            );
            assert_eq!(actual, expected);
            for (i, edges) in scalar.iter().enumerate() {
                assert_eq!(
                    graph.neighbors_of(i).collect::<Vec<_>>(),
                    *edges,
                    "{width}×{height} from {:?}",
                    nodes[i]
                );
            }
        }
    }

    #[test]
    fn wall_detour_endpoints_are_preserved() {
        let mut grid = Grid::new(10, 10).expect("grid");
        for x in 0..8 {
            grid.set_cell(crate::Point::new(x, 5), crate::grid::Cell::Blocked)
                .expect("block");
        }
        let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(0.0, 9.0));
        let (result, _) = AnyAngleVisibilityGraphOracle.search_with_diagnostics(&grid, request);
        let result = result.expect("valid request");
        assert!(
            result.is_found(),
            "wall detour should be reachable: {result:?}"
        );
        let path = result.path().expect("path");
        assert_eq!(path.points().first(), Some(&request.start));
        assert_eq!(path.points().last(), Some(&request.goal));
    }

    #[test]
    fn finite_2x2_vertex_pairs_are_oracle_connected() {
        let oracle = AnyAngleVisibilityGraphOracle;
        for mask in 0u16..(1 << 4) {
            let mut grid = Grid::new(2, 2).expect("grid");
            for y in 0..2 {
                for x in 0..2 {
                    if mask & (1 << (y * 2 + x)) != 0 {
                        grid.set_cell(crate::Point::new(x, y), crate::grid::Cell::Blocked)
                            .expect("block");
                    }
                }
            }
            for sy in 0..=2 {
                for sx in 0..=2 {
                    for gy in 0..=2 {
                        for gx in 0..=2 {
                            if sx == gx && sy == gy {
                                continue;
                            }
                            let request = AnyAngleSearchRequest::new(
                                Point2::new(sx as f64, sy as f64),
                                Point2::new(gx as f64, gy as f64),
                            );
                            let (result, _) = oracle.search_with_diagnostics(&grid, request);
                            let result = result.expect("valid request");
                            assert!(
                                result.is_found(),
                                "mask={mask:04b} ({sx},{sy})->({gx},{gy}) should be reachable"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn open_field_corner_oracle_finds_diagonal() {
        let grid = Grid::new(10, 10).expect("grid");
        let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(9.0, 9.0));
        let (result, _) = AnyAngleVisibilityGraphOracle.search_with_diagnostics(&grid, request);
        let result = result.expect("valid request");
        assert!(result.is_found(), "open field should be reachable");
        assert!(approximately_equal(
            result.path().expect("path").cost(),
            9.0 * 2.0_f64.sqrt(),
        ));
    }
}
