//! Immutable Polyanya indexes for a single mesh snapshot. Cell indices address
//! connectivity labels and portal rows. Portal indices identify both supporting
//! cell edges, even when several openings connect the same pair of cells.

use super::{EndpointCells, PortalIndex, search_intervals};
use crate::{
    Navmesh, NavmeshPortal, NavmeshQuery, NavmeshQueryResult, NavmeshSearchResult, Point2,
    PreparedNavmesh, PreparedNavmeshBuildError, PreparedNavmeshBuilder, StaticPreparedNavmesh,
    StaticPreparedNavmeshBuilder,
};

/// Validates and indexes a static mesh for repeated exact interval searches.
///
/// [`PreparedNavmeshBuilder::preprocess`] clones the mesh and builds a cell
/// bounds tree, connected components and portal indexes. This trades setup
/// time and memory for cheaper queries. For one route, use [`super::Polyanya`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PolyanyaBuilder;

impl PreparedNavmeshBuilder for PolyanyaBuilder {
    type Map = PreparedPolyanya;

    fn name(&self) -> &'static str {
        "prepared-polyanya"
    }

    fn preprocess(&self, mesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = StaticPreparedNavmeshBuilder.preprocess(mesh)?;
        let portals = PortalIndex::new(mesh);
        let edges = mesh
            .portals()
            .iter()
            .map(|portal| {
                [portal.left_cell, portal.right_cell].map(|cell| {
                    mesh.cells()[cell]
                        .boundary_edge(portal.start, portal.end)
                        .expect("validated portal")
                })
            })
            .collect();
        Ok(PreparedPolyanya {
            prepared,
            portals,
            edges,
        })
    }
}

/// Reusable [`super::Polyanya`] search on an owned snapshot.
///
/// Queries may vary both endpoints and run concurrently. Each search owns its
/// queue, path history and budget. Changes to the original mesh do not update
/// this snapshot. Rebuild from the current mesh after geometry or availability
/// changes.
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedPolyanya {
    prepared: StaticPreparedNavmesh,
    portals: PortalIndex,
    // First vertex of each supporting edge, in left/right cell order.
    edges: Vec<[usize; 2]>,
}

impl PreparedPolyanya {
    /// Returns the builder for this snapshot type.
    #[must_use]
    pub fn builder() -> PolyanyaBuilder {
        PolyanyaBuilder
    }

    /// Routes through the snapshot with the same portal order and expansion
    /// accounting as [`super::Polyanya`]. A point on a shared edge can belong
    /// to either cell. Search considers both, even if the connectivity check
    /// reached only one. Disconnected endpoints return `NoPath` with zero visits.
    ///
    /// # Errors
    ///
    /// Returns [`crate::NavmeshSearchError`] if an endpoint lies outside the
    /// mesh or the query exhausts its search budget.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        let starts = self.endpoint_cells(query.start);
        let goals = self.endpoint_cells(query.goal);
        let connectivity = self.search_connectivity(starts.as_slice(), goals.as_slice());
        search_intervals(
            self.navmesh(),
            query,
            connectivity,
            starts.as_slice(),
            goals.as_slice(),
            Some(&self.edges),
            Some(&self.prepared),
            |cell| self.portals.from(cell),
        )
    }

    fn endpoint_cells(&self, point: Point2) -> EndpointCells {
        self.prepared.endpoint_cells(point)
    }

    /// Fast connectivity check for [`Self::search`], which only needs
    /// `InvalidStart`, `InvalidGoal`, `NoPath`, or whether endpoints share a cell.
    /// Its connected pair can differ from the one [`Self::connectivity`] reports.
    fn search_connectivity(&self, starts: &[usize], goals: &[usize]) -> NavmeshQueryResult {
        if starts.is_empty() {
            return NavmeshQueryResult::InvalidStart;
        }
        if goals.is_empty() {
            return NavmeshQueryResult::InvalidGoal;
        }
        let component = self.prepared.components();
        // Fast path for interior endpoints (single cell each).
        if let (&[start_cell], &[goal_cell]) = (starts, goals) {
            return if component[start_cell] == component[goal_cell] {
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
        // Both slices are sorted in ascending mesh order. Check shared cell first.
        let (mut i, mut j) = (0, 0);
        while i < starts.len() && j < goals.len() {
            match starts[i].cmp(&goals[j]) {
                std::cmp::Ordering::Equal => {
                    return NavmeshQueryResult::Connected {
                        start_cell: starts[i],
                        goal_cell: goals[j],
                    };
                }
                std::cmp::Ordering::Less => i += 1,
                std::cmp::Ordering::Greater => j += 1,
            }
        }
        for &s in starts {
            let cs = component[s];
            for &g in goals {
                if cs == component[g] {
                    return NavmeshQueryResult::Connected {
                        start_cell: s,
                        goal_cell: g,
                    };
                }
            }
        }
        NavmeshQueryResult::NoPath {
            start_cell: starts[0],
            goal_cell: goals[0],
        }
    }

    /// Connectivity with the same endpoint cells as [`Navmesh::query`].
    fn connectivity(&self, starts: &[usize], goals: &[usize]) -> NavmeshQueryResult {
        if let (&[start_cell], &[goal_cell]) = (starts, goals) {
            let component = self.prepared.components();
            return if component[start_cell] == component[goal_cell] {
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
        // Component labels alone cannot recover the deterministic BFS
        // witness when either endpoint lies on multiple cells.
        self.navmesh()
            .query_cells(starts.iter().copied(), goals.iter().copied(), |cell| {
                self.portals.from(cell).map(|(_, neighbor)| neighbor)
            })
    }
}

impl PreparedNavmesh for PreparedPolyanya {
    fn name(&self) -> &'static str {
        PolyanyaBuilder.name()
    }

    fn navmesh(&self) -> &Navmesh {
        self.prepared.navmesh()
    }

    fn locate_point(&self, point: Point2) -> Option<usize> {
        self.prepared.locate_point(point)
    }

    fn locate_cells(&self, point: Point2) -> Vec<usize> {
        self.prepared.locate_cells(point)
    }

    fn query(&self, query: NavmeshQuery) -> NavmeshQueryResult {
        self.connectivity(
            self.endpoint_cells(query.start).as_slice(),
            self.endpoint_cells(query.goal).as_slice(),
        )
    }

    fn cells_connected(&self, start: usize, goal: usize) -> bool {
        self.prepared.cells_connected(start, goal)
    }

    fn neighbors(&self, cell: usize) -> Option<&[usize]> {
        self.prepared.neighbors(cell)
    }

    fn portals_from(&self, cell: usize) -> Option<&[NavmeshPortal]> {
        self.prepared.portals_from(cell)
    }

    fn portal_between(&self, left: usize, right: usize) -> Option<NavmeshPortal> {
        self.prepared.portal_between(left, right)
    }
}
