//! Build-once / query-many contracts for navmesh adjacency snapshots.
//!
//! # Role
//!
//! This module is the **prepared substrate**, not a solver. A
//! [`PreparedNavmeshBuilder`] clones a validated static [`Navmesh`] and indexes
//! neighbors and portals for repeated lookup. Algorithm lanes (notably TRA* in
//! [`crate::algorithms::tra_star`]) wrap these tables and add routing or
//! waypoint-cache policy; they still rebuild through the same preprocess contract.
//!
//! # Immutability and dynamic updates
//!
//! Prepared maps are **immutable snapshots**. Dynamic availability never patches
//! them in place. When [`crate::DynamicNavmeshState::prepared_stale`] is set,
//! discard the map and rebuild from a fresh
//! [`crate::DynamicNavmeshState::materialize`] snapshot (see
//! [`crate::DynamicPreparedNavmeshQuery`]).
//!
//! # Query contract
//!
//! Locate/query defaults still delegate to the owned mesh. The value of
//! preparation is indexed neighbor and portal access for corridor search and
//! prepared pathfinders, plus a stable builder `name()` for reports.

use std::collections::VecDeque;

use condor_geometry::polygonal::WorldBounds;
use condor_geometry::spatial::BoundsTree;

use crate::navmesh::{
    CellTree, EndpointCells, NavmeshValidationError, PortalAdjacency, WalkAccel, cell_bounds,
    convex_polygons_disjoint_interior, corridor::NavmeshCorridor,
};
use crate::{Navmesh, NavmeshPortal, NavmeshQuery, NavmeshQueryResult, Point2};

/// Preprocesses a validated static navmesh into an immutable prepared map.
///
/// Builders may add indexing, acceleration, or algorithm-specific caches (TRA*
/// waypoint databases). The starter [`StaticPreparedNavmeshBuilder`] only
/// materializes adjacency tables. Callers must re-run preprocess after any mesh
/// or availability change—maps are not updated in place.
pub trait PreparedNavmeshBuilder {
    /// Immutable prepared map type produced by this builder.
    type Map: PreparedNavmesh;

    /// Stable builder name for reports and dynamic-query metadata.
    fn name(&self) -> &'static str;

    /// Validates and snapshots `navmesh` into a query-ready prepared map.
    ///
    /// # Errors
    ///
    /// Returns [`PreparedNavmeshBuildError`] when the source mesh fails validation.
    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError>;
}

/// Immutable prepared navmesh snapshot with fast adjacency and portal lookup.
///
/// Owns (or borrows through) a static [`Navmesh`]. Default locate/query methods
/// forward to that mesh so connectivity semantics match the unprepared substrate.
pub trait PreparedNavmesh {
    /// Stable prepared-map name (usually the builder name).
    fn name(&self) -> &'static str;

    /// Owned static mesh snapshot this preparation was built from.
    fn navmesh(&self) -> &Navmesh;

    /// First cell containing `point`; see [`Navmesh::locate_point`].
    fn locate_point(&self, point: Point2) -> Option<usize> {
        self.navmesh().locate_point(point)
    }

    /// All cells containing `point`; see [`Navmesh::locate_cells`].
    fn locate_cells(&self, point: Point2) -> Vec<usize> {
        self.navmesh().locate_cells(point)
    }

    /// Cell-graph connectivity for `query`; see [`Navmesh::query`].
    fn query(&self, query: NavmeshQuery) -> NavmeshQueryResult {
        self.navmesh().query_cells(
            self.locate_cells(query.start).into_iter(),
            self.locate_cells(query.goal).into_iter(),
            |cell| self.neighbors(cell).unwrap_or(&[]).iter().copied(),
        )
    }

    /// Indexed neighbor cell list for `cell_index`, or `None` if out of range.
    fn neighbors(&self, cell_index: usize) -> Option<&[usize]>;

    /// Indexed portals incident to `cell_index`, or `None` if out of range.
    fn portals_from(&self, cell_index: usize) -> Option<&[NavmeshPortal]>;

    /// Portal joining two cells when one was recorded at preprocess time.
    ///
    /// If multiple portals connect the same pair, the first in navmesh order wins
    /// (matches corridor materialization).
    fn portal_between(&self, left_cell: usize, right_cell: usize) -> Option<NavmeshPortal>;

    /// BFS over prepared neighbors: whether `start_cell` can reach `goal_cell`.
    ///
    /// Out-of-range indices return `false`. Prefer this over scanning raw portals
    /// when the prepared index is already available.
    fn cells_connected(&self, start_cell: usize, goal_cell: usize) -> bool {
        let cell_count = self.navmesh().cells().len();
        if start_cell >= cell_count || goal_cell >= cell_count {
            return false;
        }

        let mut seen = vec![false; cell_count];
        let mut frontier = VecDeque::from([start_cell]);
        seen[start_cell] = true;

        while let Some(cell_index) = frontier.pop_front() {
            if cell_index == goal_cell {
                return true;
            }

            let Some(neighbors) = self.neighbors(cell_index) else {
                continue;
            };

            for &neighbor in neighbors {
                if neighbor >= seen.len() || seen[neighbor] {
                    continue;
                }
                seen[neighbor] = true;
                frontier.push_back(neighbor);
            }
        }

        false
    }

    /// Builds a [`NavmeshCorridor`] for a known cell sequence using the owned mesh portals.
    ///
    /// Returns `None` when `cells` is empty or any consecutive pair lacks a portal.
    fn materialize_corridor(
        &self,
        start: Point2,
        goal: Point2,
        cells: &[usize],
    ) -> Option<NavmeshCorridor> {
        NavmeshCorridor::from_cells_with(start, goal, cells, |left, right| {
            self.portal_between(left, right)
        })
    }
}

/// Prepared navmesh preprocess failed because the source mesh failed validation.
///
/// Fail-closed: builders do not emit a partial prepared map when validation fails.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum PreparedNavmeshBuildError {
    /// Source [`Navmesh`] failed [`Navmesh::validate`] during preprocess.
    #[error("invalid navmesh: {source}")]
    InvalidNavmesh {
        /// Underlying cell/portal validation failure.
        #[from]
        source: NavmeshValidationError,
    },
}

/// Starter builder that indexes neighbors and portals from a static navmesh.
///
/// Validates and clones the mesh. Neighbor and portal rows share the same
/// order so a neighbor's position also identifies the corresponding portal.
#[derive(Debug, Clone, Copy, Default)]
pub struct StaticPreparedNavmeshBuilder;

impl PreparedNavmeshBuilder for StaticPreparedNavmeshBuilder {
    type Map = StaticPreparedNavmesh;

    fn name(&self) -> &'static str {
        "static-prepared-navmesh"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        navmesh
            .validate()
            .map_err(PreparedNavmeshBuildError::from)?;

        let cell_count = navmesh.cells().len();
        let mut offsets = vec![0usize; cell_count + 1];
        for portal in navmesh.portals() {
            offsets[portal.left_cell] += 1;
            offsets[portal.right_cell] += 1;
        }
        let mut total = 0usize;
        for slot in &mut offsets[..cell_count] {
            let deg = *slot;
            total += deg;
            *slot = total;
        }
        offsets[cell_count] = total;

        let mut neighbors = vec![0usize; total];
        let mut portals = vec![
            NavmeshPortal {
                left_cell: 0,
                right_cell: 0,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(0.0, 0.0),
            };
            total
        ];
        for &portal in navmesh.portals().iter().rev() {
            offsets[portal.right_cell] -= 1;
            let rpos = offsets[portal.right_cell];
            neighbors[rpos] = portal.left_cell;
            portals[rpos] = portal;

            offsets[portal.left_cell] -= 1;
            let lpos = offsets[portal.left_cell];
            neighbors[lpos] = portal.right_cell;
            portals[lpos] = portal;
        }

        // Pre-sorted deduplicated neighbor CSR for allocation-free corridor BFS.
        let mut sorted_bfs_offsets = Vec::with_capacity(cell_count + 1);
        let mut sorted_bfs_neighbors = Vec::with_capacity(total);
        for cell in 0..cell_count {
            sorted_bfs_offsets.push(sorted_bfs_neighbors.len());
            let start = sorted_bfs_neighbors.len();
            sorted_bfs_neighbors.extend_from_slice(&neighbors[offsets[cell]..offsets[cell + 1]]);
            let slice = &mut sorted_bfs_neighbors[start..];
            if slice.len() > 1 {
                slice.sort_unstable();
                let mut write = 1usize;
                for read in 1..slice.len() {
                    if slice[read] != slice[write - 1] {
                        slice[write] = slice[read];
                        write += 1;
                    }
                }
                sorted_bfs_neighbors.truncate(start + write);
            }
        }
        sorted_bfs_offsets.push(sorted_bfs_neighbors.len());

        let mut component = vec![usize::MAX; cell_count];
        let mut pending = Vec::new();
        for root in 0..cell_count {
            if component[root] != usize::MAX {
                continue;
            }
            component[root] = root;
            pending.push(root);
            while let Some(cell) = pending.pop() {
                for &next in
                    &sorted_bfs_neighbors[sorted_bfs_offsets[cell]..sorted_bfs_offsets[cell + 1]]
                {
                    if component[next] == usize::MAX {
                        component[next] = root;
                        pending.push(next);
                    }
                }
            }
        }
        let bounds: Vec<WorldBounds> = navmesh.cells().iter().map(cell_bounds).collect();
        let cells = (cell_count >= 8).then(|| BoundsTree::new(bounds.iter().copied()));
        let disjoint_cell_interiors = if let Some(ref tree) = cells {
            let mut disjoint = true;
            'outer: for (i, &bound) in bounds.iter().enumerate() {
                let ring_i = navmesh.cells()[i].vertices();
                for j in tree.overlapping(bound) {
                    if j > i
                        && !convex_polygons_disjoint_interior(ring_i, navmesh.cells()[j].vertices())
                    {
                        disjoint = false;
                        break 'outer;
                    }
                }
            }
            disjoint
        } else {
            let mut disjoint = true;
            'outer_small: for i in 0..cell_count {
                let ring_i = navmesh.cells()[i].vertices();
                for j in (i + 1)..cell_count {
                    if !convex_polygons_disjoint_interior(ring_i, navmesh.cells()[j].vertices()) {
                        disjoint = false;
                        break 'outer_small;
                    }
                }
            }
            disjoint
        };

        Ok(StaticPreparedNavmesh {
            navmesh: navmesh.clone(),
            offsets,
            neighbors,
            portals,
            sorted_bfs_offsets,
            sorted_bfs_neighbors,
            cells,
            disjoint_cell_interiors,
            component,
        })
    }
}

/// Pass-through prepared snapshot owning a cloned navmesh and adjacency indexes.
///
/// Safe to share across queries until the underlying availability overlay changes;
/// then rebuild rather than mutating this type.
#[derive(Debug, Clone, PartialEq)]
pub struct StaticPreparedNavmesh {
    navmesh: Navmesh,
    offsets: Vec<usize>,
    neighbors: Vec<usize>,
    portals: Vec<NavmeshPortal>,
    sorted_bfs_offsets: Vec<usize>,
    sorted_bfs_neighbors: Vec<usize>,
    cells: Option<BoundsTree>,
    disjoint_cell_interiors: bool,
    component: Vec<usize>,
}

impl StaticPreparedNavmesh {
    /// Returns the default static prepared builder.
    #[must_use]
    pub fn builder() -> StaticPreparedNavmeshBuilder {
        StaticPreparedNavmeshBuilder
    }

    pub(crate) fn walk_accel(&self) -> WalkAccel<'_> {
        WalkAccel {
            cells: self.cells.as_ref().map(|tree| CellTree::Borrowed {
                tree,
                all_disjoint: self.disjoint_cell_interiors,
            }),
            portals: PortalAdjacency::FlatPortals {
                offsets: &self.offsets,
                portals: &self.portals,
            },
        }
    }

    #[inline]
    pub(crate) fn sorted_neighbors(&self, cell: usize) -> &[usize] {
        if cell + 1 < self.sorted_bfs_offsets.len() {
            &self.sorted_bfs_neighbors
                [self.sorted_bfs_offsets[cell]..self.sorted_bfs_offsets[cell + 1]]
        } else {
            &[]
        }
    }

    pub(crate) fn endpoint_cells(&self, point: Point2) -> EndpointCells {
        let mut found = EndpointCells::Empty;
        if let Some(tree) = self.cells.as_ref() {
            for id in tree
                .overlapping(WorldBounds::new(point, point))
                .filter(|&id| self.navmesh.cells()[id].contains_point_inclusive(point))
            {
                found.push(id);
            }
            found.sort_if_many();
        } else {
            for id in self.navmesh.containing_cells(point) {
                found.push(id);
            }
        }
        found
    }

    pub(crate) fn materialize_owned_corridor(
        &self,
        start: Point2,
        goal: Point2,
        cells: Vec<usize>,
    ) -> Option<NavmeshCorridor> {
        NavmeshCorridor::from_owned_cells_with(start, goal, cells, |left, right| {
            self.portal_between(left, right)
        })
    }

    #[cfg(feature = "polyanya")]
    pub(crate) fn components(&self) -> &[usize] {
        &self.component
    }
}

impl PreparedNavmesh for StaticPreparedNavmesh {
    fn name(&self) -> &'static str {
        "static-prepared-navmesh"
    }

    fn navmesh(&self) -> &Navmesh {
        &self.navmesh
    }

    fn locate_point(&self, point: Point2) -> Option<usize> {
        if let Some(tree) = self.cells.as_ref() {
            tree.overlapping(WorldBounds::new(point, point))
                .filter(|&id| self.navmesh.cells()[id].contains_point_inclusive(point))
                .min()
        } else {
            self.navmesh.locate_point(point)
        }
    }

    fn locate_cells(&self, point: Point2) -> Vec<usize> {
        if let Some(tree) = self.cells.as_ref() {
            let mut found: Vec<usize> = tree
                .overlapping(WorldBounds::new(point, point))
                .filter(|&id| self.navmesh.cells()[id].contains_point_inclusive(point))
                .collect();
            found.sort_unstable();
            found
        } else {
            self.navmesh.locate_cells(point)
        }
    }

    fn query(&self, query: NavmeshQuery) -> NavmeshQueryResult {
        let starts = self.endpoint_cells(query.start);
        if starts.as_slice().is_empty() {
            return NavmeshQueryResult::InvalidStart;
        }
        let goals = self.endpoint_cells(query.goal);
        if goals.as_slice().is_empty() {
            return NavmeshQueryResult::InvalidGoal;
        }
        if let (&[start_cell], &[goal_cell]) = (starts.as_slice(), goals.as_slice()) {
            return if self.component[start_cell] == self.component[goal_cell] {
                NavmeshQueryResult::Connected {
                    start_cell,
                    goal_cell,
                }
            } else {
                NavmeshQueryResult::NoPath {
                    start_cell,
                    goal_cell,
                }
            };
        }
        self.navmesh.query_cells(
            starts.as_slice().iter().copied(),
            goals.as_slice().iter().copied(),
            |cell| {
                self.neighbors[self.offsets[cell]..self.offsets[cell + 1]]
                    .iter()
                    .copied()
            },
        )
    }

    fn cells_connected(&self, start_cell: usize, goal_cell: usize) -> bool {
        self.component
            .get(start_cell)
            .is_some_and(|label| Some(label) == self.component.get(goal_cell))
    }

    fn neighbors(&self, cell_index: usize) -> Option<&[usize]> {
        if cell_index + 1 < self.offsets.len() {
            Some(&self.neighbors[self.offsets[cell_index]..self.offsets[cell_index + 1]])
        } else {
            None
        }
    }

    fn portals_from(&self, cell_index: usize) -> Option<&[NavmeshPortal]> {
        if cell_index + 1 < self.offsets.len() {
            Some(&self.portals[self.offsets[cell_index]..self.offsets[cell_index + 1]])
        } else {
            None
        }
    }

    fn portal_between(&self, left_cell: usize, right_cell: usize) -> Option<NavmeshPortal> {
        // Both rows follow mesh order, so the shorter one gives the same first opening.
        let left = self.neighbors(left_cell)?;
        let right = self.neighbors(right_cell)?;
        let (from, row, to) = if left.len() <= right.len() {
            (left_cell, left, right_cell)
        } else {
            (right_cell, right, left_cell)
        };
        let index = row.iter().position(|&neighbor| neighbor == to)?;
        Some(self.portals[self.offsets[from] + index])
    }
}

#[cfg(test)]
mod tests {
    use super::{PreparedNavmesh, PreparedNavmeshBuilder, StaticPreparedNavmesh};
    use crate::navmesh::corridor::NavmeshCorridor;
    use crate::{Navmesh, NavmeshCell, NavmeshPortal, Point2};

    #[test]
    fn portal_between_selects_same_portal_as_corridor_for_duplicate_pair() {
        let p0 = NavmeshPortal {
            left_cell: 0,
            right_cell: 1,
            start: Point2::new(2.0, 0.0),
            end: Point2::new(2.0, 2.0),
        };
        let p1 = NavmeshPortal {
            left_cell: 0,
            right_cell: 1,
            start: Point2::new(2.0, 2.0),
            end: Point2::new(2.0, 4.0),
        };
        let navmesh = Navmesh::new(
            vec![
                NavmeshCell::new(
                    "left",
                    vec![
                        Point2::new(0.0, 0.0),
                        Point2::new(2.0, 0.0),
                        Point2::new(2.0, 4.0),
                        Point2::new(0.0, 4.0),
                    ],
                ),
                NavmeshCell::new(
                    "right",
                    vec![
                        Point2::new(2.0, 0.0),
                        Point2::new(4.0, 0.0),
                        Point2::new(4.0, 4.0),
                        Point2::new(2.0, 4.0),
                    ],
                ),
            ],
            vec![p0, p1],
        );
        navmesh
            .validate()
            .expect("two-portal navmesh should validate");

        let prepared = StaticPreparedNavmesh::builder()
            .preprocess(&navmesh)
            .expect("preprocess should succeed");

        assert_eq!(prepared.portal_between(0, 1), Some(p0));
        assert_eq!(prepared.portal_between(1, 0), Some(p0));

        let corridor = NavmeshCorridor::from_cells(
            &navmesh,
            Point2::new(1.0, 1.0),
            Point2::new(3.0, 1.0),
            &[0, 1],
        )
        .expect("corridor should build");
        assert_eq!(corridor.portals[0], p0);
    }
}
