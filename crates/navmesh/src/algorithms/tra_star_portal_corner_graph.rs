//! Private candidate: prepared portal-corner seed table for TRA* routing.
//!
//! # Current implementation
//!
//! Eager directed portal midpoint + corner cache on top of base TRA* corridor →
//! funnel. Not a global portal-corner visibility graph search; cost parity with
//! [`super::tra_star::TRAStarBuilder`] is expected when seeds match corridor
//! portals. Global Euclidean exactness remains a hypothesis for a future redesign.
//!
//! # Hypothesis and contract
//!
//! A prepared portal-corner visibility graph with an exact query overlay can
//! provide global Euclidean exactness and repeated-query wins where the current
//! corridor-local refinement has no global proof. It implements the existing
//! [`crate::PreparedNavmeshBuilder`] lifecycle: preprocess one valid static
//! mesh, then run many queries against that immutable snapshot.
//!
//! The candidate is private: it is not re-exported from the crate root. Public
//! callers continue to use the waypoint-database policies in [`super::tra_star`].
//!
//! # Non-negotiable constraints
//!
//! - Preserve typed invalid-endpoint errors, valid no-path results, and a
//!   walkable witness from the requested start through the requested goal.
//! - Search still runs the corridor → portal seed → funnel → walkability pipeline.
//! - Prepared maps remain immutable snapshots. Availability changes materialize
//!   a new static mesh and require preprocessing again.
//!
//! # Preprocess structure
//!
//! Preprocess wraps base TRA* adjacency preparation and materializes a
//! **portal-corner graph**: every directed cell transition stores the portal
//! midpoint plus both portal corner vertices. Search seeds the funnel from those
//! stored midpoints and refines against the stored corners (not re-scanned raw
//! portals), so the graph is used at query time.
//!
//! # Evidence and promotion
//!
//! Implement under the ordinary navmesh owner route: `just test-navmesh-lib`
//! and `just clippy-navmesh-lib`. Before a public decision, require
//! fixture-backed endpoint/walkability conformance (`just test-navmesh-conformance`),
//! exact differential evidence (`just test-navmesh-oracles` or one declared
//! `just test-navmesh-oracle <test>` case), and reproducible prepared-query
//! evidence through `just bench-navmesh-prepared`. Promotion requires zero oracle
//! mismatches and a declared preprocess/query break-even.

use std::collections::{BTreeMap, VecDeque};

use super::channel_search::portal_midpoint;
use super::tra_star::{PreparedTRAStar, TRAStarBuilder};
use crate::navmesh::points_equal;
use crate::{
    Navmesh, NavmeshQuery, NavmeshQueryResult, NavmeshSearchResult, Point2, PolygonPath,
    PreparedNavmesh, PreparedNavmeshBuildError, PreparedNavmeshBuilder,
};

const EPSILON: f64 = 1e-9;

/// Prepared portal-corner graph builder for exact-style multi-query navmesh routing.
///
/// Private candidate surface: preprocess clones a validated static mesh, indexes
/// adjacency via base TRA*, and stores portal midpoints plus corner vertices for
/// search-time funnel seeding.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarPortalCornerGraphBuilder;

impl TRAStarPortalCornerGraphBuilder {
    /// Stable portfolio id while the candidate remains private.
    pub const CANDIDATE_ID: &str = "exact-navmesh-routing/C001-portal-corner-graph";

    /// Returns a builder instance (same as [`Default`]).
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl PreparedNavmeshBuilder for TRAStarPortalCornerGraphBuilder {
    type Map = PreparedTRAStarPortalCornerGraph;

    fn name(&self) -> &'static str {
        "tra-star-portal-corner-graph"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(PreparedTRAStarPortalCornerGraph::from_prepared(prepared))
    }
}

/// Directed portal transition corners used as funnel seeds at search time.
#[derive(Debug, Clone, Copy, PartialEq)]
struct PortalCornerTransition {
    midpoint: Point2,
    start_corner: Point2,
    end_corner: Point2,
}

/// Immutable prepared TRA* map with a portal-corner graph beside adjacency tables.
///
/// Preprocess once, then [`Self::search`] per query. Drop and rebuild when the
/// source mesh or availability overlay changes; this type is not patched in place.
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedTRAStarPortalCornerGraph {
    prepared: PreparedTRAStar,
    /// Directed `(from_cell, to_cell)` → midpoint + portal corners.
    corner_graph: BTreeMap<(usize, usize), PortalCornerTransition>,
    /// Deduplicated portal corner vertices and midpoints (inspect / evidence).
    corner_vertices: Vec<Point2>,
}

impl PreparedTRAStarPortalCornerGraph {
    /// Returns a [`TRAStarPortalCornerGraphBuilder`] for preprocess entry.
    #[must_use]
    pub fn builder() -> TRAStarPortalCornerGraphBuilder {
        TRAStarPortalCornerGraphBuilder
    }

    /// Underlying base TRA* prepared surface.
    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        &self.prepared
    }

    /// Number of directed portal transitions stored in the corner graph.
    #[must_use]
    pub fn corner_transition_count(&self) -> usize {
        self.corner_graph.len()
    }

    /// Number of unique portal corner / midpoint vertices retained at preprocess.
    #[must_use]
    pub fn corner_vertex_count(&self) -> usize {
        self.corner_vertices.len()
    }

    /// Routes using the prepared portal-corner graph for midpoint seeds and
    /// corner refinement, then funnel string-pull with a walkable witness.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        let (start_cell, goal_cell) = match self.prepared.query(query) {
            NavmeshQueryResult::Connected {
                start_cell,
                goal_cell,
            } => (start_cell, goal_cell),
            NavmeshQueryResult::InvalidStart => {
                return Err(crate::NavmeshSearchError::InvalidStart { point: query.start });
            }
            NavmeshQueryResult::InvalidGoal => {
                return Err(crate::NavmeshSearchError::InvalidGoal { point: query.goal });
            }
            NavmeshQueryResult::NoPath { .. } => return crate::navmesh::search_not_found(0),
        };

        if points_equal(query.start, query.goal) {
            return crate::navmesh::search_found(
                PolygonPath::from_points(vec![query.start])
                    .expect("polygon path contains at least one point"),
                1,
            );
        }

        let (Some(cells), visited_nodes) =
            search_prepared_cell_corridor(&self.prepared, start_cell, goal_cell, query.budget)?
        else {
            return crate::navmesh::search_not_found(0);
        };

        let Some(corridor) = self
            .prepared
            .materialize_corridor(query.start, query.goal, &cells)
        else {
            return crate::navmesh::search_not_found(visited_nodes);
        };

        // Search-time use of the corner graph: seed midpoints and refine corners.
        let midpoint_seed = self.midpoint_seed_from_corner_graph(&cells, &corridor);
        let baseline_points = crate::navmesh::funnel::pull_string(
            self.prepared.navmesh(),
            &corridor,
            midpoint_seed.clone(),
        );
        if baseline_points.len() >= 2 && !self.prepared.navmesh().path_is_walkable(&baseline_points)
        {
            return crate::navmesh::search_not_found(visited_nodes);
        }

        let refined_seed = self.refine_with_corner_graph(
            self.prepared.navmesh(),
            &corridor,
            &cells,
            midpoint_seed,
        );
        let refined_points =
            crate::navmesh::funnel::pull_string(self.prepared.navmesh(), &corridor, refined_seed);

        let chosen_points = if refined_points.len() >= 2
            && self.prepared.navmesh().path_is_walkable(&refined_points)
            && path_cost(&refined_points) + EPSILON < path_cost(&baseline_points)
        {
            refined_points
        } else {
            baseline_points
        };

        crate::navmesh::search_found(
            PolygonPath::from_points(chosen_points)
                .expect("polygon path contains at least one point"),
            visited_nodes,
        )
    }

    fn from_prepared(prepared: PreparedTRAStar) -> Self {
        let mut corner_graph = BTreeMap::new();
        let mut corner_vertices = Vec::new();

        for cell_index in 0..prepared.navmesh().cells().len() {
            let Some(portals) = prepared.portals_from(cell_index) else {
                continue;
            };

            for &portal in portals {
                let neighbor = if portal.left_cell == cell_index {
                    portal.right_cell
                } else {
                    portal.left_cell
                };
                let midpoint = portal_midpoint(&portal);
                let transition = PortalCornerTransition {
                    midpoint,
                    start_corner: portal.start,
                    end_corner: portal.end,
                };
                corner_graph
                    .entry((cell_index, neighbor))
                    .or_insert(transition);

                push_unique_point(&mut corner_vertices, midpoint);
                push_unique_point(&mut corner_vertices, portal.start);
                push_unique_point(&mut corner_vertices, portal.end);
            }
        }

        Self {
            prepared,
            corner_graph,
            corner_vertices,
        }
    }

    fn midpoint_seed_from_corner_graph(
        &self,
        cells: &[usize],
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
    ) -> Vec<Point2> {
        cells
            .windows(2)
            .enumerate()
            .map(|(index, pair)| {
                self.corner_graph
                    .get(&(pair[0], pair[1]))
                    .map(|transition| transition.midpoint)
                    .or_else(|| {
                        corridor
                            .portals
                            .get(index)
                            .copied()
                            .map(|portal| portal_midpoint(&portal))
                    })
                    .unwrap_or(corridor.goal)
            })
            .collect()
    }

    fn refine_with_corner_graph(
        &self,
        navmesh: &Navmesh,
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
        cells: &[usize],
        seed_points: Vec<Point2>,
    ) -> Vec<Point2> {
        if seed_points.is_empty() {
            return seed_points;
        }

        let mut refined = seed_points;
        let max_passes = corridor.portals.len().max(1);

        for _ in 0..max_passes {
            let mut improved = false;

            for index in 0..corridor.portals.len() {
                let (start_corner, end_corner) = cells
                    .get(index)
                    .zip(cells.get(index + 1))
                    .and_then(|(from, to)| self.corner_graph.get(&(*from, *to)))
                    .map(|t| (t.start_corner, t.end_corner))
                    .unwrap_or_else(|| {
                        let portal = corridor.portals[index];
                        (portal.start, portal.end)
                    });

                let prev = if index == 0 {
                    corridor.start
                } else {
                    refined[index - 1]
                };
                let next = if index + 1 == refined.len() {
                    corridor.goal
                } else {
                    refined[index + 1]
                };

                let current = refined[index];
                let current_cost = local_turn_cost(prev, current, next);

                let mut best_point = current;
                let mut best_cost = current_cost;
                for candidate in [start_corner, end_corner] {
                    if !navmesh.segment_is_walkable(prev, candidate)
                        || !navmesh.segment_is_walkable(candidate, next)
                    {
                        continue;
                    }

                    let candidate_cost = local_turn_cost(prev, candidate, next);
                    if candidate_cost + EPSILON < best_cost {
                        best_point = candidate;
                        best_cost = candidate_cost;
                    }
                }

                if !points_equal(best_point, current) {
                    refined[index] = best_point;
                    improved = true;
                }
            }

            if !improved {
                break;
            }
        }

        refined
    }
}

impl PreparedNavmesh for PreparedTRAStarPortalCornerGraph {
    fn name(&self) -> &'static str {
        "tra-star-portal-corner-graph"
    }

    fn navmesh(&self) -> &Navmesh {
        self.prepared.navmesh()
    }

    fn neighbors(&self, cell_index: usize) -> Option<&[usize]> {
        self.prepared.neighbors(cell_index)
    }

    fn portals_from(&self, cell_index: usize) -> Option<&[crate::NavmeshPortal]> {
        self.prepared.portals_from(cell_index)
    }

    fn portal_between(&self, left_cell: usize, right_cell: usize) -> Option<crate::NavmeshPortal> {
        self.prepared.portal_between(left_cell, right_cell)
    }
}

fn push_unique_point(points: &mut Vec<Point2>, point: Point2) {
    if !points.iter().any(|existing| points_equal(*existing, point)) {
        points.push(point);
    }
}

fn search_prepared_cell_corridor(
    prepared: &impl PreparedNavmesh,
    start_cell: usize,
    goal_cell: usize,
    budget: condor_core::SearchBudget,
) -> Result<(Option<Vec<usize>>, usize), crate::NavmeshSearchError> {
    let cell_count = prepared.navmesh().cells().len();
    if start_cell >= cell_count || goal_cell >= cell_count {
        return Ok((None, 0));
    }

    let mut seen = vec![false; cell_count];
    let mut parents = vec![None; cell_count];
    let mut frontier = VecDeque::from([start_cell]);
    let mut visited_nodes = 0;
    let watch = condor_core::BudgetWatch::start(budget);

    seen[start_cell] = true;
    parents[start_cell] = Some(start_cell);

    while let Some(cell_index) = frontier.pop_front() {
        visited_nodes += 1;
        if cell_index == goal_cell {
            return Ok((
                reconstruct_cell_path(&parents, start_cell, goal_cell),
                visited_nodes,
            ));
        }

        watch.check(visited_nodes)?;

        let Some(prepared_neighbors) = prepared.neighbors(cell_index) else {
            continue;
        };
        let mut neighbors = prepared_neighbors.to_vec();
        neighbors.sort_unstable();

        for neighbor in neighbors {
            if neighbor >= seen.len() || seen[neighbor] {
                continue;
            }

            seen[neighbor] = true;
            parents[neighbor] = Some(cell_index);
            frontier.push_back(neighbor);
        }
    }

    Ok((None, visited_nodes))
}

fn reconstruct_cell_path(
    parents: &[Option<usize>],
    start_cell: usize,
    goal_cell: usize,
) -> Option<Vec<usize>> {
    let mut cells = vec![goal_cell];
    let mut current = goal_cell;

    while current != start_cell {
        let parent = parents[current]?;
        cells.push(parent);
        current = parent;
    }

    cells.reverse();
    Some(cells)
}

fn local_turn_cost(prev: Point2, current: Point2, next: Point2) -> f64 {
    segment_cost(prev, current) + segment_cost(current, next)
}

fn path_cost(points: &[Point2]) -> f64 {
    points
        .windows(2)
        .map(|segment| segment_cost(segment[0], segment[1]))
        .sum()
}

fn segment_cost(a: Point2, b: Point2) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::{PreparedTRAStarPortalCornerGraph, TRAStarPortalCornerGraphBuilder};
    use crate::{
        Navmesh, NavmeshCell, NavmeshPortal, NavmeshQuery, Point2, PreparedNavmesh,
        PreparedNavmeshBuilder, SearchOutcome, TRAStarBuilder,
    };
    use condor_core::SearchPathCost;

    #[test]
    fn retains_candidate_id() {
        assert_eq!(
            TRAStarPortalCornerGraphBuilder::CANDIDATE_ID,
            "exact-navmesh-routing/C001-portal-corner-graph"
        );
    }

    #[test]
    fn invalid_endpoints_are_typed_errors() {
        let (mesh, query) = two_cell_mesh();
        let prepared = TRAStarPortalCornerGraphBuilder
            .preprocess(&mesh)
            .expect("valid mesh");
        let invalid_start = NavmeshQuery::new(Point2::new(-1.0, -1.0), query.goal);
        let err = prepared
            .search(invalid_start)
            .expect_err("outside start must fail");
        assert!(err.to_string().contains("start"));

        let invalid_goal = NavmeshQuery::new(query.start, Point2::new(-1.0, -1.0));
        let err = prepared
            .search(invalid_goal)
            .expect_err("outside goal must fail");
        assert!(err.to_string().contains("goal"));
    }

    #[test]
    fn valid_no_path_on_disconnected_mesh() {
        let mesh = disconnected_mesh();
        let prepared = TRAStarPortalCornerGraphBuilder
            .preprocess(&mesh)
            .expect("valid disconnected mesh");
        let no_path = NavmeshQuery::new(Point2::new(0.5, 0.5), Point2::new(3.5, 0.5));
        assert!(matches!(
            prepared.search(no_path).expect("classification query"),
            SearchOutcome::NoPath { .. }
        ));
    }

    #[test]
    fn walkable_witness_on_connected_mesh() {
        let (mesh, query) = three_cell_turn_mesh();
        let prepared = TRAStarPortalCornerGraphBuilder
            .preprocess(&mesh)
            .expect("valid mesh");
        assert!(prepared.corner_transition_count() > 0);
        assert!(prepared.corner_vertex_count() > 0);
        assert_eq!(prepared.name(), "tra-star-portal-corner-graph");

        let outcome = prepared.search(query).expect("valid search");
        let path = outcome.path().expect("path found");
        assert!(mesh.path_is_walkable(path.points()));
        assert!(path.points().first().is_some_and(|p| {
            (p.x - query.start.x).abs() < 1e-9 && (p.y - query.start.y).abs() < 1e-9
        }));
        assert!(path.points().last().is_some_and(|p| {
            (p.x - query.goal.x).abs() < 1e-9 && (p.y - query.goal.y).abs() < 1e-9
        }));
    }

    #[test]
    fn cost_parity_vs_tra_star_builder() {
        let (mesh, query) = three_cell_turn_mesh();
        let base = TRAStarBuilder.preprocess(&mesh).expect("base preprocess");
        let corner = TRAStarPortalCornerGraphBuilder
            .preprocess(&mesh)
            .expect("corner preprocess");

        let base_outcome = base.search(query).expect("base search");
        let corner_outcome = corner.search(query).expect("corner search");
        assert!(base_outcome.is_found());
        assert!(corner_outcome.is_found());

        let base_cost = base_outcome.path().expect("base path").path_cost();
        let corner_cost = corner_outcome.path().expect("corner path").path_cost();
        assert!(
            (base_cost - corner_cost).abs() < 1e-9,
            "base cost {base_cost} vs corner cost {corner_cost}"
        );
    }

    #[test]
    fn builder_entrypoint_matches_preprocess() {
        let (mesh, _) = two_cell_mesh();
        let via_const = TRAStarPortalCornerGraphBuilder::new()
            .preprocess(&mesh)
            .expect("preprocess");
        let via_builder = PreparedTRAStarPortalCornerGraph::builder()
            .preprocess(&mesh)
            .expect("builder preprocess");
        assert_eq!(
            via_const.corner_transition_count(),
            via_builder.corner_transition_count()
        );
        assert_eq!(
            via_const.prepared_tra_star().name(),
            via_builder.prepared_tra_star().name()
        );
    }

    fn two_cell_mesh() -> (Navmesh, NavmeshQuery) {
        let mesh = Navmesh::new(
            vec![
                NavmeshCell::new(
                    "left",
                    vec![
                        Point2::new(0.0, 0.0),
                        Point2::new(1.0, 0.0),
                        Point2::new(1.0, 1.0),
                        Point2::new(0.0, 1.0),
                    ],
                ),
                NavmeshCell::new(
                    "right",
                    vec![
                        Point2::new(1.0, 0.0),
                        Point2::new(2.0, 0.0),
                        Point2::new(2.0, 1.0),
                        Point2::new(1.0, 1.0),
                    ],
                ),
            ],
            vec![NavmeshPortal {
                left_cell: 0,
                right_cell: 1,
                start: Point2::new(1.0, 0.0),
                end: Point2::new(1.0, 1.0),
            }],
        );
        let query = NavmeshQuery::new(Point2::new(0.5, 0.5), Point2::new(1.5, 0.5));
        (mesh, query)
    }

    fn disconnected_mesh() -> Navmesh {
        Navmesh::new(
            vec![
                NavmeshCell::new(
                    "left",
                    vec![
                        Point2::new(0.0, 0.0),
                        Point2::new(1.0, 0.0),
                        Point2::new(1.0, 1.0),
                        Point2::new(0.0, 1.0),
                    ],
                ),
                NavmeshCell::new(
                    "right",
                    vec![
                        Point2::new(3.0, 0.0),
                        Point2::new(4.0, 0.0),
                        Point2::new(4.0, 1.0),
                        Point2::new(3.0, 1.0),
                    ],
                ),
            ],
            Vec::new(),
        )
    }

    fn three_cell_turn_mesh() -> (Navmesh, NavmeshQuery) {
        let mesh = Navmesh::new(
            vec![
                NavmeshCell::new(
                    "left",
                    vec![
                        Point2::new(0.0, 0.0),
                        Point2::new(4.0, 0.0),
                        Point2::new(4.0, 4.0),
                        Point2::new(0.0, 4.0),
                    ],
                ),
                NavmeshCell::new(
                    "middle",
                    vec![
                        Point2::new(4.0, 0.0),
                        Point2::new(8.0, 0.0),
                        Point2::new(8.0, 4.0),
                        Point2::new(4.0, 4.0),
                    ],
                ),
                NavmeshCell::new(
                    "top",
                    vec![
                        Point2::new(4.0, 4.0),
                        Point2::new(8.0, 4.0),
                        Point2::new(8.0, 8.0),
                        Point2::new(4.0, 8.0),
                    ],
                ),
            ],
            vec![
                NavmeshPortal {
                    left_cell: 0,
                    right_cell: 1,
                    start: Point2::new(4.0, 0.0),
                    end: Point2::new(4.0, 4.0),
                },
                NavmeshPortal {
                    left_cell: 1,
                    right_cell: 2,
                    start: Point2::new(4.0, 4.0),
                    end: Point2::new(8.0, 4.0),
                },
            ],
        );
        let query = NavmeshQuery::new(Point2::new(1.0, 1.0), Point2::new(7.0, 7.0));
        (mesh, query)
    }
}
