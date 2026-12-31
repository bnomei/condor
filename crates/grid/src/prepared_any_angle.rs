//! Reusable Euclidean visibility graph for a static grid.
//!
//! [`PreparedAnyAngleGridBuilder`] indexes every grid vertex. Below 128 cell
//! rows it stores one visibility mask per source vertex and target column,
//! plus a shared table of Euclidean lengths. Taller grids store neighbors and
//! lengths in compressed sparse row (CSR) form. [`crate::Anya`] searches the
//! same graph without retaining it between queries.

use crate::{
    Grid,
    algorithms::any_angle_visibility_graph_kernel::{
        DijkstraSearchStats, VisibilityGraphBuildStats, VisibilityGraphCsr, build_corner_csr,
        elide_collinear_points, path_endpoints_match_request, reconstruct_path, run_dijkstra_csr,
    },
    any_angle::geometry::{
        approximately_equal, canonicalize_grid_vertex, count_boundary_edges, is_endpoint_valid,
        retained_visibility_vertices, segment_is_legal, validated_any_angle_path,
    },
    any_angle::{
        AnyAngleSearchError, AnyAngleSearchRequest, AnyAngleSearchResult, AnyAngleSearchStats,
    },
    search::SearchOutcome,
};
use condor_core::Point2;

/// Maximum number of grid vertices admitted by the node check.
///
/// Open 64×64 grids retain 4,225 vertices and remain admitted. Open 128×128
/// retains 16,641 vertices and is rejected before pair enumeration.
pub const PREPARED_ANY_ANGLE_NODE_BUDGET: usize = 10_000;

/// Conservative upper bound on possible directed visibility edges.
///
/// Preflight assumes `n·(n−1)` edges even on obstructed grids, so admission
/// depends on the vertex count rather than the obstacle layout.
pub const PREPARED_ANY_ANGLE_DIRECTED_EDGE_BUDGET: usize = 32_000_000;

/// Limit on projected vertex and CSR array bytes, not peak memory usage.
/// Excludes the grid snapshot, spare capacity and temporary build storage.
///
/// The projection assumes CSR entries for every directed pair, even on grids
/// that store bit masks and need less. It is the first limit a growing grid
/// reaches, at about 4,600 vertices.
pub const PREPARED_ANY_ANGLE_RETAINED_BYTES_BUDGET: usize = 256_000_000;

/// Maximum CSR neighbor/weight index storable in `u32`.
pub const PREPARED_ANY_ANGLE_CSR_U32_INDEX_LIMIT: u32 = u32::MAX;

/// Vertex limit for repeated preprocessing in the default prepared-v2 Criterion
/// lane. Exceeding it alone does not prevent building a prepared graph.
pub const PREPARED_ANY_ANGLE_DEFAULT_BENCHMARK_NODE_BUDGET: usize = 2_000;

/// Builds an immutable visibility graph for repeated grid-vertex searches.
///
/// Before enumerating pairs, checks the vertex count, projected directed edges,
/// retained bytes and CSR index capacity. A failed check returns no partial graph.
#[derive(Debug, Clone, Copy, Default)]
pub struct PreparedAnyAngleGridBuilder;

impl PreparedAnyAngleGridBuilder {
    /// Constructs the default prepared any-angle builder.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Stable builder identity for reports and benchmarks.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        "prepared-any-angle-grid"
    }

    /// Snapshots `grid` into a prepared visibility graph.
    ///
    /// # Errors
    ///
    /// Returns [`PreparedAnyAngleGridBuildError`] when the vertex list or
    /// projected graph exceeds a preflight limit. The vertex list is allocated
    /// before these checks; the limits do not cap peak memory use.
    pub fn preprocess(
        &self,
        grid: &Grid,
    ) -> Result<PreparedAnyAngleGrid, PreparedAnyAngleGridBuildError> {
        PreparedAnyAngleGrid::build(grid)
    }

    /// Classifies whether `grid` belongs in the default prepared-v2 benchmark lane.
    ///
    /// This performs only retained-vertex discovery and conservative preflight; it
    /// never enumerates visibility pairs or allocates the prepared CSR.
    #[must_use]
    pub fn default_benchmark_admission(&self, grid: &Grid) -> PreparedAnyAngleBenchmarkAdmission {
        let node_count = retained_visibility_vertices(grid).len();
        match preflight_build_limits(node_count) {
            Err(error) => PreparedAnyAngleBenchmarkAdmission::Unsupported { error },
            Ok(()) if node_count > PREPARED_ANY_ANGLE_DEFAULT_BENCHMARK_NODE_BUDGET => {
                PreparedAnyAngleBenchmarkAdmission::DeferredHeavy { node_count }
            }
            Ok(()) => PreparedAnyAngleBenchmarkAdmission::Measure { node_count },
        }
    }
}

/// A grid snapshot and its all-vertex visibility graph.
///
/// Every valid endpoint is already a graph vertex. Queries share the graph, not
/// frontier or predecessor state. Rebuild to pick up changes to walkability;
/// cell traversal costs do not affect Euclidean segment lengths.
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedAnyAngleGrid {
    grid: Grid,
    nodes: Vec<Point2>,
    csr: VisibilityGraphCsr,
    build_diagnostics: PreparedAnyAngleBuildDiagnostics,
}

impl PreparedAnyAngleGrid {
    /// Returns the matching prepared builder.
    #[must_use]
    pub fn builder() -> PreparedAnyAngleGridBuilder {
        PreparedAnyAngleGridBuilder::new()
    }

    /// Stable prepared-map identity.
    #[must_use]
    pub fn name(&self) -> &'static str {
        PreparedAnyAngleGridBuilder::new().name()
    }

    /// Owned immutable grid snapshot used for legality and endpoint validation.
    #[must_use]
    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    /// All grid vertices in `(x, y)` order, with `y` varying fastest.
    #[must_use]
    pub fn nodes(&self) -> &[Point2] {
        &self.nodes
    }

    /// Build-time diagnostics recorded during preprocess.
    #[must_use]
    pub fn build_diagnostics(&self) -> &PreparedAnyAngleBuildDiagnostics {
        &self.build_diagnostics
    }

    /// Searches for a shortest Euclidean path on the snapshot's visibility graph.
    ///
    /// Coordinates snap to the nearest vertex within `1e-9` per axis. Equal or
    /// mutually visible endpoints return a two-point path with one visit;
    /// otherwise `visited_nodes` counts vertices settled by Dijkstra. Edge
    /// lengths use `f64` with a relative tolerance of `1e-12` for predecessor
    /// ties. Prepared searches do not enforce `request.budget`.
    ///
    /// # Errors
    ///
    /// Returns [`AnyAngleSearchError`] for negative, non-finite, off-vertex or
    /// out-of-bounds endpoints. A completed search without a route returns
    /// [`SearchOutcome::NoPath`].
    pub fn search(&self, request: AnyAngleSearchRequest) -> AnyAngleSearchResult {
        self.search_impl(request, false).0
    }

    /// Runs [`Self::search`] with separate counters for direct visibility and
    /// Dijkstra. Invalid requests return zeroed diagnostics.
    ///
    /// Disables turn and distance pruning on bit-mask graphs to count queue
    /// updates and superseded entries.
    pub fn search_with_diagnostics(
        &self,
        request: AnyAngleSearchRequest,
    ) -> (AnyAngleSearchResult, PreparedAnyAngleQueryDiagnostics) {
        self.search_impl(request, true)
    }

    fn search_impl(
        &self,
        request: AnyAngleSearchRequest,
        track_stale: bool,
    ) -> (AnyAngleSearchResult, PreparedAnyAngleQueryDiagnostics) {
        let Some(start) = canonicalize_grid_vertex(request.start) else {
            return (
                Err(AnyAngleSearchError::InvalidStart {
                    point: request.start,
                }),
                PreparedAnyAngleQueryDiagnostics::default(),
            );
        };
        let Some(goal) = canonicalize_grid_vertex(request.goal) else {
            return (
                Err(AnyAngleSearchError::InvalidGoal {
                    point: request.goal,
                }),
                PreparedAnyAngleQueryDiagnostics::default(),
            );
        };
        if !is_endpoint_valid(&self.grid, start) {
            return (
                Err(AnyAngleSearchError::InvalidStart {
                    point: request.start,
                }),
                PreparedAnyAngleQueryDiagnostics::default(),
            );
        }
        if !is_endpoint_valid(&self.grid, goal) {
            return (
                Err(AnyAngleSearchError::InvalidGoal {
                    point: request.goal,
                }),
                PreparedAnyAngleQueryDiagnostics::default(),
            );
        }
        let request = AnyAngleSearchRequest::new(start, goal);

        if approximately_equal(request.start.x, request.goal.x)
            && approximately_equal(request.start.y, request.goal.y)
        {
            let path = validated_any_angle_path(&self.grid, vec![request.start, request.goal])
                .expect("start equals goal path is non-empty");
            return (
                Ok(SearchOutcome::found(
                    path,
                    AnyAngleSearchStats { visited_nodes: 1 },
                )),
                PreparedAnyAngleQueryDiagnostics {
                    path_point_count: 2,
                    ..PreparedAnyAngleQueryDiagnostics::default()
                },
            );
        }

        let mut query_diagnostics = PreparedAnyAngleQueryDiagnostics {
            direct_start_goal_tested: true,
            ..Default::default()
        };
        query_diagnostics.endpoint_visibility_tests += 1;
        if segment_is_legal(&self.grid, request.start, request.goal) {
            query_diagnostics.direct_start_goal_visible = true;
            let path = validated_any_angle_path(&self.grid, vec![request.start, request.goal])
                .expect("direct visible segment should validate");
            return (
                Ok(SearchOutcome::found(
                    path,
                    AnyAngleSearchStats { visited_nodes: 1 },
                )),
                PreparedAnyAngleQueryDiagnostics {
                    path_point_count: 2,
                    ..query_diagnostics
                },
            );
        }

        // The failed direct check also answers the endpoint-edge test. Count
        // both logical tests without tracing the same segment again.
        query_diagnostics.endpoint_visibility_tests += 1;
        // Preflight admits only grids small enough that all integer vertices
        // are distinct, in the x-major order of retained_visibility_vertices.
        let index = |p: Point2| p.x as usize * (self.grid.height() + 1) + p.y as usize;
        let start_index = index(start);
        let goal_index = index(goal);

        let mut search_stats = DijkstraSearchStats::default();
        let watch = crate::search::BudgetWatch::start(request.budget);
        let search = match run_dijkstra_csr(
            &self.csr,
            self.nodes.len(),
            start_index,
            goal_index,
            &mut search_stats,
            &watch,
            track_stale,
        ) {
            Ok(outcome) => outcome,
            Err(reason) => {
                return (
                    Err(crate::any_angle::budget_error(reason)),
                    query_diagnostics,
                );
            }
        };
        query_diagnostics.settled_nodes = search_stats.settled_nodes;
        query_diagnostics.pushes = search_stats.pushes;
        query_diagnostics.stale_pops = search_stats.stale_pops;

        let Some(predecessors) = search else {
            return (
                Ok(SearchOutcome::no_path(AnyAngleSearchStats {
                    visited_nodes: query_diagnostics.settled_nodes,
                })),
                query_diagnostics,
            );
        };

        let mut path_points = reconstruct_path(&self.nodes, &predecessors, goal_index);
        elide_collinear_points(&self.grid, &mut path_points);
        query_diagnostics.path_point_count = path_points.len();

        let Ok(path) = validated_any_angle_path(&self.grid, path_points) else {
            return (
                Ok(SearchOutcome::no_path(AnyAngleSearchStats {
                    visited_nodes: query_diagnostics.settled_nodes,
                })),
                query_diagnostics,
            );
        };
        if !path_endpoints_match_request(&path, request) {
            return (
                Ok(SearchOutcome::no_path(AnyAngleSearchStats {
                    visited_nodes: query_diagnostics.settled_nodes,
                })),
                query_diagnostics,
            );
        }

        (
            Ok(SearchOutcome::found(
                path,
                AnyAngleSearchStats {
                    visited_nodes: query_diagnostics.settled_nodes,
                },
            )),
            query_diagnostics,
        )
    }

    fn build(grid: &Grid) -> Result<Self, PreparedAnyAngleGridBuildError> {
        let boundary_edges = count_boundary_edges(grid);
        let nodes = retained_visibility_vertices(grid);
        preflight_build_limits(nodes.len())?;

        let mut build_stats = VisibilityGraphBuildStats::default();
        let csr = build_corner_csr(grid, &nodes, boundary_edges, &mut build_stats);
        let node_bytes = nodes.len() * size_of::<Point2>();
        let build_diagnostics = PreparedAnyAngleBuildDiagnostics {
            boundary_edges,
            prepared_nodes: nodes.len(),
            directed_edges: csr.directed_edge_count(),
            visibility_checks: build_stats.visibility_checks,
            accepted_undirected_edges: build_stats.accepted_undirected_edges,
            retained_bytes: node_bytes + csr.retained_bytes(),
        };

        Ok(Self {
            grid: grid.clone(),
            nodes,
            csr,
            build_diagnostics,
        })
    }
}

/// Default-measurement classification for the prepared-v2 Criterion lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreparedAnyAngleBenchmarkAdmission {
    /// The grid meets both preprocessing and default measurement limits.
    Measure { node_count: usize },
    /// The grid passes preflight but exceeds the default measurement limit.
    DeferredHeavy { node_count: usize },
    /// The scenario is rejected by the normal prepared-map preflight policy.
    Unsupported {
        error: PreparedAnyAngleGridBuildError,
    },
}

/// Build-time diagnostics for a prepared any-angle visibility graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreparedAnyAngleBuildDiagnostics {
    /// Exposed unit sides of blocked cells, including those on the grid border.
    pub boundary_edges: usize,
    pub prepared_nodes: usize,
    /// Directed visibility edges, two per accepted undirected edge.
    pub directed_edges: usize,
    /// Unordered vertex pairs considered, including implicit and batched checks.
    pub visibility_checks: usize,
    pub accepted_undirected_edges: usize,
    /// Vertex bytes plus the visibility masks and length table or the CSR
    /// arrays. Excludes the grid snapshot, auxiliary cell and turn masks,
    /// spare capacity and temporary storage.
    pub retained_bytes: usize,
}

/// Per-query diagnostics for prepared any-angle search.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PreparedAnyAngleQueryDiagnostics {
    /// One for a direct visibility test, plus one when a failed test also
    /// rules out the endpoint edge without tracing the segment again.
    pub endpoint_visibility_tests: usize,
    /// Edges added at query time. Always zero because both endpoints are prepared.
    pub endpoint_accepted_edges: usize,
    /// False for invalid or coincident endpoints.
    pub direct_start_goal_tested: bool,
    /// True only when a direct visibility test ran and succeeded.
    pub direct_start_goal_visible: bool,
    /// Dijkstra settlements, zero for equal or directly visible endpoints.
    pub settled_nodes: usize,
    /// Queue insertions and updates: one for the start and one per accepted
    /// distance update.
    pub pushes: usize,
    /// Superseded entries that a heap with duplicates would have discarded.
    pub stale_pops: usize,
    /// Vertices after collinear simplification, before final validation.
    pub path_point_count: usize,
}

/// Error returned when prepared any-angle preprocessing fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PreparedAnyAngleGridBuildError {
    /// Retained vertex count exceeds the supported repeated-query budget.
    #[error("prepared any-angle graph exceeds supported node budget ({node_count} > {limit})")]
    NodeBudgetExceeded { node_count: usize, limit: usize },
    /// Possible directed-edge count exceeds the supported repeated-query budget.
    #[error(
        "prepared any-angle graph exceeds supported directed-edge budget ({edge_count} > {limit})"
    )]
    DirectedEdgeBudgetExceeded { edge_count: usize, limit: usize },
    /// Projected vertex and dense CSR storage exceeds the byte limit.
    #[error("prepared any-angle graph exceeds supported retained-byte budget ({bytes} > {limit})")]
    RetainedBytesBudgetExceeded { bytes: usize, limit: usize },
    /// CSR offset/neighbor indices would overflow `u32`.
    #[error("prepared any-angle graph exceeds CSR u32 index capacity ({index_count} > {limit})")]
    CsrIndexCapacityExceeded { index_count: u64, limit: u32 },
}

fn preflight_build_limits(node_count: usize) -> Result<(), PreparedAnyAngleGridBuildError> {
    if node_count > PREPARED_ANY_ANGLE_NODE_BUDGET {
        return Err(PreparedAnyAngleGridBuildError::NodeBudgetExceeded {
            node_count,
            limit: PREPARED_ANY_ANGLE_NODE_BUDGET,
        });
    }

    let directed_edge_upper_bound = node_count.checked_mul(node_count.saturating_sub(1)).ok_or(
        PreparedAnyAngleGridBuildError::DirectedEdgeBudgetExceeded {
            edge_count: usize::MAX,
            limit: PREPARED_ANY_ANGLE_DIRECTED_EDGE_BUDGET,
        },
    )?;
    if directed_edge_upper_bound > PREPARED_ANY_ANGLE_DIRECTED_EDGE_BUDGET {
        return Err(PreparedAnyAngleGridBuildError::DirectedEdgeBudgetExceeded {
            edge_count: directed_edge_upper_bound,
            limit: PREPARED_ANY_ANGLE_DIRECTED_EDGE_BUDGET,
        });
    }

    let retained_bytes = conservative_retained_bytes_upper_bound(node_count).ok_or(
        PreparedAnyAngleGridBuildError::RetainedBytesBudgetExceeded {
            bytes: usize::MAX,
            limit: PREPARED_ANY_ANGLE_RETAINED_BYTES_BUDGET,
        },
    )?;
    if retained_bytes > PREPARED_ANY_ANGLE_RETAINED_BYTES_BUDGET {
        return Err(
            PreparedAnyAngleGridBuildError::RetainedBytesBudgetExceeded {
                bytes: retained_bytes,
                limit: PREPARED_ANY_ANGLE_RETAINED_BYTES_BUDGET,
            },
        );
    }

    let offset_capacity = node_count.saturating_add(1) as u64;
    let index_capacity = directed_edge_upper_bound as u64;
    if offset_capacity > u64::from(PREPARED_ANY_ANGLE_CSR_U32_INDEX_LIMIT)
        || index_capacity > u64::from(PREPARED_ANY_ANGLE_CSR_U32_INDEX_LIMIT)
    {
        return Err(PreparedAnyAngleGridBuildError::CsrIndexCapacityExceeded {
            index_count: offset_capacity.max(index_capacity),
            limit: PREPARED_ANY_ANGLE_CSR_U32_INDEX_LIMIT,
        });
    }

    Ok(())
}

fn conservative_retained_bytes_upper_bound(node_count: usize) -> Option<usize> {
    let directed_edges = node_count.checked_mul(node_count.saturating_sub(1))?;
    let node_bytes = node_count.checked_mul(size_of::<Point2>())?;
    let offset_bytes = node_count.saturating_add(1).checked_mul(size_of::<u32>())?;
    let neighbor_bytes = directed_edges.checked_mul(size_of::<u32>())?;
    let weight_bytes = directed_edges.checked_mul(size_of::<f64>())?;
    node_bytes
        .checked_add(offset_bytes)?
        .checked_add(neighbor_bytes)?
        .checked_add(weight_bytes)
}
