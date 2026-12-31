//! Private `grid_preprocessing` candidate for weighted four-way separator searches.
//!
//! Every route from `x < width / 2` to the other side crosses a walkable cell
//! on the cut column. For endpoints on opposite sides, minimize the representable
//! sum `dist(start, portal) + dist(portal, goal)`, breaking ties by portal index.
//! For distinct endpoints, same-side queries, empty cuts and failed joins
//! fall back to Dijkstra from the start.

use std::{cmp::Ordering, collections::BinaryHeap};

use crate::{
    grid::Grid,
    path::Path,
    point::Point,
    preprocessed_grid::{
        PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
        PreprocessedGridMetadata, metadata_for_grid,
    },
    search::{SearchRequest, SearchResult},
};

/// Stores one full-grid Dijkstra field per walkable cell on the cut column.
/// Unlike HPA* and subgoal preprocessing, this accepts non-unit entry costs.
#[derive(Debug, Clone, Copy, Default)]
pub struct SeparatorPortalHierarchyBuilder;

impl SeparatorPortalHierarchyBuilder {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "static-weighted-grid/exact-separator-portal-hierarchy";

    /// Constructs the default mid-cut separator builder.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl PreprocessedGridBuilder for SeparatorPortalHierarchyBuilder {
    type Map = PreparedSeparatorPortalHierarchy;

    fn name(&self) -> &'static str {
        "separator-portal-hierarchy"
    }

    fn preprocess(&self, grid: &Grid) -> Result<Self::Map, PreprocessedGridBuildError> {
        let snapshot = grid.clone();
        let mid = snapshot.width() / 2;
        let mut portals = Vec::new();
        for y in 0..snapshot.height() {
            let point = Point::new(mid, y);
            if snapshot.is_walkable(point)
                && let Some(index) = snapshot.index_of(point)
            {
                portals.push(index);
            }
        }

        let portal_fields: Vec<DistanceField> = portals
            .iter()
            .map(|&portal_index| dijkstra_field(&snapshot, portal_index))
            .collect();

        Ok(PreparedSeparatorPortalHierarchy {
            grid: snapshot,
            mid_x: mid,
            portals,
            portal_fields,
            metadata: metadata_for_grid(
                grid,
                "separator-portal-hierarchy",
                "separator-portal-query",
            ),
        })
    }
}

/// Immutable grid snapshot and directed distance fields from its portals.
///
/// The candidate does not enforce search budgets. A stitched path reports the
/// start plus the portal count as visits, not the expansions of the start field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedSeparatorPortalHierarchy {
    grid: Grid,
    mid_x: usize,
    portals: Vec<usize>,
    portal_fields: Vec<DistanceField>,
    metadata: PreprocessedGridMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DistanceField {
    dist: Vec<Option<usize>>,
    parents: Vec<Option<usize>>,
}

impl PreparedGridSearch for PreparedSeparatorPortalHierarchy {
    fn name(&self) -> &'static str {
        self.metadata.builder_name
    }

    fn grid(&self) -> &Grid {
        &self.grid
    }

    fn metadata(&self) -> &PreprocessedGridMetadata {
        &self.metadata
    }

    fn search(&self, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(&self.grid, request)?;
        let Some(start_index) = self.grid.index_of(request.start) else {
            return crate::search::not_found(0);
        };
        let Some(goal_index) = self.grid.index_of(request.goal) else {
            return crate::search::not_found(0);
        };

        if request.start == request.goal {
            return crate::search::found(
                Path::from_steps(vec![request.start]).expect("path contains at least one point"),
                1,
            );
        }

        let start_side = side_of(request.start.x, self.mid_x);
        let goal_side = side_of(request.goal.x, self.mid_x);

        if start_side != goal_side
            && !self.portals.is_empty()
            && let Some(answer) = self.try_portal_stitch(start_index, goal_index)
        {
            return crate::search::found(answer.path, answer.visited_nodes);
        }

        dijkstra_search(
            &self.grid,
            start_index,
            goal_index,
            request.start,
            request.goal,
        )
    }
}

struct StitchAnswer {
    path: Path,
    visited_nodes: usize,
}

impl PreparedSeparatorPortalHierarchy {
    fn try_portal_stitch(&self, start_index: usize, goal_index: usize) -> Option<StitchAnswer> {
        // Reversing a portal distance would charge the start instead of the
        // portal. Compute the first leg from the start on every stitch attempt.
        let start_field = dijkstra_field(&self.grid, start_index);

        let mut best: Option<(usize, usize, usize)> = None; // cost, portal_index, field_idx
        for (field_idx, portal_index) in self.portals.iter().copied().enumerate() {
            let Some(to_portal) = start_field.dist[portal_index] else {
                continue;
            };
            let Some(to_goal) = self.portal_fields[field_idx].dist[goal_index] else {
                continue;
            };
            let Some(total) = to_portal.checked_add(to_goal) else {
                continue;
            };
            let replace = best.is_none_or(|(best_cost, best_portal, _)| {
                (total, portal_index) < (best_cost, best_portal)
            });
            if replace {
                best = Some((total, portal_index, field_idx));
            }
        }

        let (total_cost, portal_index, field_idx) = best?;
        let portal_field = &self.portal_fields[field_idx];

        // Both parent chains run backwards. Orient each leg before joining them
        // and include the shared portal only once.
        let mut steps = reconstruct_from_field(
            &self.grid,
            &start_field,
            portal_index,
            start_index,
            start_field.dist[portal_index].expect("start→portal"),
        )
        .steps()
        .to_vec();
        steps.reverse();

        let mut tail = reconstruct_from_field(
            &self.grid,
            portal_field,
            goal_index,
            portal_index,
            portal_field.dist[goal_index].expect("portal→goal"),
        )
        .steps()
        .to_vec();
        tail.reverse();
        if tail.first() == Some(&self.grid.point_from_index(portal_index)) {
            tail.remove(0);
        }
        steps.extend(tail);

        let path = Path::from_steps_with_cost(steps, total_cost)
            .expect("stitched path contains at least one point");
        Some(StitchAnswer {
            path,
            visited_nodes: self.portals.len().saturating_add(1),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

fn side_of(x: usize, mid_x: usize) -> Side {
    if x < mid_x { Side::Left } else { Side::Right }
}

fn dijkstra_field(grid: &Grid, source_index: usize) -> DistanceField {
    let mut dist = vec![None; grid.cell_count()];
    let mut parents = vec![None; grid.cell_count()];
    let mut frontier = BinaryHeap::from([FrontierEntry {
        cost_so_far: 0,
        index: source_index,
    }]);
    dist[source_index] = Some(0);

    while let Some(entry) = frontier.pop() {
        if dist[entry.index] != Some(entry.cost_so_far) {
            continue;
        }
        let current = grid.point_from_index(entry.index);
        for neighbor in grid.neighbors4(current) {
            let neighbor_index = grid
                .index_of(neighbor)
                .expect("walkable neighbors must exist inside the grid");
            let edge_cost = grid
                .traversal_cost(neighbor)
                .expect("walkable neighbors must have a traversal cost");
            let Some(next_cost) = entry.cost_so_far.checked_add(edge_cost) else {
                continue;
            };
            if dist[neighbor_index].is_some_and(|best| next_cost >= best) {
                continue;
            }
            dist[neighbor_index] = Some(next_cost);
            parents[neighbor_index] = Some(entry.index);
            frontier.push(FrontierEntry {
                cost_so_far: next_cost,
                index: neighbor_index,
            });
        }
    }

    DistanceField { dist, parents }
}

fn dijkstra_search(
    grid: &Grid,
    start_index: usize,
    goal_index: usize,
    start: Point,
    goal: Point,
) -> SearchResult {
    if !grid.is_reachable(start, goal) {
        return crate::search::not_found(0);
    }

    let field = dijkstra_field(grid, start_index);
    let Some(total_cost) = field.dist[goal_index] else {
        return crate::search::not_found(0);
    };
    crate::search::found(
        reconstruct_from_field(grid, &field, goal_index, start_index, total_cost),
        1,
    )
}

/// Returns steps from `from_index` back to `source_index`. The supplied cost
/// prices the forward trip, so callers need to reverse the steps for that trip.
fn reconstruct_from_field(
    grid: &Grid,
    field: &DistanceField,
    from_index: usize,
    source_index: usize,
    total_cost: usize,
) -> Path {
    let mut current_index = from_index;
    let mut steps = vec![grid.point_from_index(from_index)];
    while current_index != source_index {
        current_index = field.parents[current_index]
            .expect("labeled node must have a parent chain to the field source");
        steps.push(grid.point_from_index(current_index));
    }
    Path::from_steps_with_cost(steps, total_cost).expect("path contains at least one point")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FrontierEntry {
    cost_so_far: usize,
    index: usize,
}

impl Ord for FrontierEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost_so_far
            .cmp(&self.cost_so_far)
            .then_with(|| other.index.cmp(&self.index))
    }
}

impl PartialOrd for FrontierEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::{
            dijkstra::Dijkstra,
            prepared_separator_portal_hierarchy::SeparatorPortalHierarchyBuilder,
        },
        grid::{Cell, Grid},
        point::Point,
        preprocessed_grid::{PreparedGridSearch, PreprocessedGridBuilder},
        search::{Pathfinder, SearchRequest},
    };

    #[test]
    fn exact_stitch_cost_matches_dijkstra() {
        let mut grid = Grid::new(7, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(3, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }
        // Only the first leg should charge the portal's entry cost.
        grid.set_traversal_cost(Point::new(3, 2), 3)
            .expect("valid cost edit");

        let prepared = SeparatorPortalHierarchyBuilder::new()
            .preprocess(&grid)
            .expect("preprocess succeeds");
        let request = SearchRequest::new(Point::new(0, 2), Point::new(6, 2));

        let candidate = prepared.search(request).expect("endpoints walkable");
        let baseline = Dijkstra.search(&grid, request).expect("endpoints walkable");

        assert!(candidate.is_found());
        assert_eq!(candidate.cost(), baseline.cost());
    }

    #[test]
    fn missing_portal_falls_back_or_no_path_never_fragment() {
        // A fully blocked cut leaves no portal for the opposite-side query.
        let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
        let mid = grid.width() / 2;
        for y in 0..3 {
            grid.set_cell(Point::new(mid, y), Cell::Blocked)
                .expect("valid grid edit");
        }

        let prepared = SeparatorPortalHierarchyBuilder::new()
            .preprocess(&grid)
            .expect("preprocess succeeds");
        let request = SearchRequest::new(Point::new(0, 1), Point::new(4, 1));
        let result = prepared.search(request).expect("endpoints walkable");
        assert!(
            !result.is_found(),
            "missing portals must not yield a local fragment"
        );

        let baseline = Dijkstra.search(&grid, request).expect("endpoints walkable");
        assert!(!baseline.is_found());
    }

    #[test]
    fn reports_when_no_path_exists() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid grid edit");
        }
        let prepared = SeparatorPortalHierarchyBuilder::new()
            .preprocess(&grid)
            .expect("preprocess succeeds");
        let result = prepared
            .search(SearchRequest::new(Point::new(0, 0), Point::new(2, 2)))
            .expect("endpoints walkable");
        assert!(!result.is_found());
    }

    #[test]
    fn retains_candidate_id() {
        assert_eq!(
            SeparatorPortalHierarchyBuilder::CANDIDATE_ID,
            "static-weighted-grid/exact-separator-portal-hierarchy"
        );
    }
}
