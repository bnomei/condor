use std::collections::BTreeMap;

use crate::{
    Navmesh, NavmeshQuery, NavmeshQueryResult, NavmeshSearchResult, Point2, PolygonPath,
    PreparedNavmesh, PreparedNavmeshBuildError, PreparedNavmeshBuilder, StaticPreparedNavmesh,
    StaticPreparedNavmeshBuilder, navmesh::adapter::points_equal,
};

const EPSILON: f64 = 1e-9;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarBuilder;

impl PreparedNavmeshBuilder for TRAStarBuilder {
    type Map = PreparedTRAStar;

    fn name(&self) -> &'static str {
        "tra-star"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = StaticPreparedNavmeshBuilder.preprocess(navmesh)?;
        Ok(PreparedTRAStar { prepared })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreparedTRAStar {
    prepared: StaticPreparedNavmesh,
}

impl PreparedTRAStar {
    #[must_use]
    pub fn builder() -> TRAStarBuilder {
        TRAStarBuilder
    }

    #[must_use]
    pub fn prepared_navmesh(&self) -> &StaticPreparedNavmesh {
        &self.prepared
    }
}

impl PreparedNavmesh for PreparedTRAStar {
    fn name(&self) -> &'static str {
        "tra-star"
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

impl PreparedTRAStar {
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(self, query, default_midpoint_seed)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarPortalTransitionCacheBuilder;

impl PreparedNavmeshBuilder for TRAStarPortalTransitionCacheBuilder {
    type Map = PreparedTRAStarPortalTransitionCache;

    fn name(&self) -> &'static str {
        "tra-star-portal-transition-cache"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(PreparedTRAStarPortalTransitionCache::from_prepared(
            prepared,
        ))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreparedTRAStarPortalTransitionCache {
    prepared: PreparedTRAStar,
    portal_transition_midpoints: BTreeMap<(usize, usize), Point2>,
}

impl PreparedTRAStarPortalTransitionCache {
    #[must_use]
    pub fn builder() -> TRAStarPortalTransitionCacheBuilder {
        TRAStarPortalTransitionCacheBuilder
    }

    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        &self.prepared
    }

    #[must_use]
    pub fn portal_transition_count(&self) -> usize {
        self.portal_transition_midpoints.len()
    }

    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(self, query, |corridor, cells| {
            self.midpoint_seed_from_transitions(cells, corridor)
        })
    }

    fn from_prepared(prepared: PreparedTRAStar) -> Self {
        let mut portal_transition_midpoints = BTreeMap::new();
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
                portal_transition_midpoints
                    .entry((cell_index, neighbor))
                    .or_insert_with(|| crate::algorithms::channel_search::portal_midpoint(&portal));
            }
        }

        Self {
            prepared,
            portal_transition_midpoints,
        }
    }

    fn midpoint_seed_from_transitions(
        &self,
        cells: &[usize],
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
    ) -> Vec<Point2> {
        cells
            .windows(2)
            .enumerate()
            .map(|(index, pair)| {
                self.portal_transition_midpoints
                    .get(&(pair[0], pair[1]))
                    .copied()
                    .or_else(|| {
                        corridor.portals.get(index).copied().map(|portal| {
                            crate::algorithms::channel_search::portal_midpoint(&portal)
                        })
                    })
                    .unwrap_or(corridor.goal)
            })
            .collect()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarWaypointDatabaseStaticBuilder;

impl PreparedNavmeshBuilder for TRAStarWaypointDatabaseStaticBuilder {
    type Map = PreparedTRAStarWaypointDatabaseStatic;

    fn name(&self) -> &'static str {
        "tra-star-waypoint-database-static"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(PreparedTRAStarWaypointDatabaseStatic::from_prepared(
            prepared,
        ))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct CellWaypointEntry {
    to_cell: usize,
    waypoint: Point2,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreparedTRAStarWaypointDatabaseStatic {
    prepared: PreparedTRAStar,
    waypoint_database: BTreeMap<usize, Vec<CellWaypointEntry>>,
}

impl PreparedTRAStarWaypointDatabaseStatic {
    #[must_use]
    pub fn builder() -> TRAStarWaypointDatabaseStaticBuilder {
        TRAStarWaypointDatabaseStaticBuilder
    }

    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        &self.prepared
    }

    #[must_use]
    pub fn waypoint_entry_count(&self) -> usize {
        self.waypoint_database
            .values()
            .map(std::vec::Vec::len)
            .sum()
    }

    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(self, query, |corridor, cells| {
            self.midpoint_seed_from_waypoint_database(cells, corridor)
        })
    }

    fn from_prepared(prepared: PreparedTRAStar) -> Self {
        let mut waypoint_database = BTreeMap::new();

        for cell_index in 0..prepared.navmesh().cells().len() {
            let Some(prepared_neighbors) = prepared.neighbors(cell_index) else {
                continue;
            };

            let mut neighbors = prepared_neighbors.to_vec();
            neighbors.sort_unstable();

            let entries = neighbors
                .into_iter()
                .filter_map(|neighbor| {
                    prepared
                        .portal_between(cell_index, neighbor)
                        .map(|portal| CellWaypointEntry {
                            to_cell: neighbor,
                            waypoint: crate::algorithms::channel_search::portal_midpoint(&portal),
                        })
                })
                .collect::<Vec<_>>();

            if !entries.is_empty() {
                waypoint_database.insert(cell_index, entries);
            }
        }

        Self {
            prepared,
            waypoint_database,
        }
    }

    fn lookup_waypoint(&self, from_cell: usize, to_cell: usize) -> Option<Point2> {
        self.waypoint_database.get(&from_cell).and_then(|entries| {
            entries
                .iter()
                .find_map(|entry| (entry.to_cell == to_cell).then_some(entry.waypoint))
        })
    }

    fn midpoint_seed_from_waypoint_database(
        &self,
        cells: &[usize],
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
    ) -> Vec<Point2> {
        cells
            .windows(2)
            .enumerate()
            .map(|(index, pair)| {
                self.lookup_waypoint(pair[0], pair[1])
                    .or_else(|| {
                        corridor.portals.get(index).copied().map(|portal| {
                            crate::algorithms::channel_search::portal_midpoint(&portal)
                        })
                    })
                    .unwrap_or(corridor.goal)
            })
            .collect()
    }
}

impl PreparedNavmesh for PreparedTRAStarWaypointDatabaseStatic {
    fn name(&self) -> &'static str {
        "tra-star-waypoint-database-static"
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

impl PreparedNavmesh for PreparedTRAStarPortalTransitionCache {
    fn name(&self) -> &'static str {
        "tra-star-portal-transition-cache"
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

fn search_with_midpoint_seed(
    prepared: &impl PreparedNavmesh,
    query: NavmeshQuery,
    midpoint_seed_builder: impl Fn(&crate::navmesh::corridor::NavmeshCorridor, &[usize]) -> Vec<Point2>,
) -> NavmeshSearchResult {
    let (start_cell, goal_cell) = match prepared.query(query) {
        NavmeshQueryResult::Connected {
            start_cell,
            goal_cell,
        } => (start_cell, goal_cell),
        NavmeshQueryResult::InvalidStart
        | NavmeshQueryResult::InvalidGoal
        | NavmeshQueryResult::NoPath { .. } => return NavmeshSearchResult::not_found(0),
    };

    if points_equal(query.start, query.goal) {
        return NavmeshSearchResult::found(PolygonPath::from_points(vec![query.start]), 1);
    }

    let (Some(cells), visited_nodes) =
        search_prepared_cell_corridor(prepared, start_cell, goal_cell)
    else {
        return NavmeshSearchResult::not_found(0);
    };

    let Some(corridor) = prepared.materialize_corridor(query.start, query.goal, &cells) else {
        return NavmeshSearchResult::not_found(visited_nodes);
    };

    let midpoint_seed = midpoint_seed_builder(&corridor, &cells);
    let baseline_points =
        crate::navmesh::funnel::pull_string(prepared.navmesh(), &corridor, midpoint_seed.clone());
    if baseline_points.len() >= 2 && !prepared.navmesh().path_is_walkable(&baseline_points) {
        return NavmeshSearchResult::not_found(visited_nodes);
    }

    let refined_seed = refine_query_locally(prepared.navmesh(), &corridor, midpoint_seed);
    let refined_points =
        crate::navmesh::funnel::pull_string(prepared.navmesh(), &corridor, refined_seed);

    let chosen_points = if refined_points.len() >= 2
        && prepared.navmesh().path_is_walkable(&refined_points)
        && path_cost(&refined_points) + EPSILON < path_cost(&baseline_points)
    {
        refined_points
    } else {
        baseline_points
    };

    NavmeshSearchResult::found(PolygonPath::from_points(chosen_points), visited_nodes)
}

fn default_midpoint_seed(
    corridor: &crate::navmesh::corridor::NavmeshCorridor,
    _cells: &[usize],
) -> Vec<Point2> {
    corridor
        .portals
        .iter()
        .map(crate::algorithms::channel_search::portal_midpoint)
        .collect()
}

fn search_prepared_cell_corridor(
    prepared: &impl PreparedNavmesh,
    start_cell: usize,
    goal_cell: usize,
) -> (Option<Vec<usize>>, usize) {
    let cell_count = prepared.navmesh().cells().len();
    let mut seen = vec![false; cell_count];
    let mut parents = vec![None; cell_count];
    let mut frontier = std::collections::VecDeque::from([start_cell]);
    let mut visited_nodes = 0;

    seen[start_cell] = true;
    parents[start_cell] = Some(start_cell);

    while let Some(cell_index) = frontier.pop_front() {
        visited_nodes += 1;
        if cell_index == goal_cell {
            return (
                reconstruct_cell_path(&parents, start_cell, goal_cell),
                visited_nodes,
            );
        }

        let Some(prepared_neighbors) = prepared.neighbors(cell_index) else {
            continue;
        };
        let mut neighbors = prepared_neighbors.to_vec();
        neighbors.sort_unstable();

        for neighbor in neighbors {
            if seen[neighbor] {
                continue;
            }

            seen[neighbor] = true;
            parents[neighbor] = Some(cell_index);
            frontier.push_back(neighbor);
        }
    }

    (None, visited_nodes)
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

fn refine_query_locally(
    navmesh: &Navmesh,
    corridor: &crate::navmesh::corridor::NavmeshCorridor,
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
            let portal = corridor.portals[index];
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
            for candidate in [portal.start, portal.end] {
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
