//! Immutable Polyanya indexes for a single mesh snapshot. Cell indices address
//! connectivity labels and portal rows. Portal indices identify both supporting
//! cell edges, even when several openings connect the same pair of cells.

use condor_geometry::spatial::{BoundsTree, ring_bounds};

use super::{EndpointCells, PortalIndex, search_intervals};
use crate::navmesh::{EPSILON, orientation};
use crate::{
    Navmesh, NavmeshCell, NavmeshPortal, NavmeshQuery, NavmeshQueryResult, NavmeshSearchResult,
    Point2, PreparedNavmesh, PreparedNavmeshBuildError, PreparedNavmeshBuilder,
    StaticPreparedNavmesh, StaticPreparedNavmeshBuilder, WorldBounds,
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
        let mut component = vec![usize::MAX; mesh.cells().len()];
        let mut pending = Vec::new();
        for root in 0..component.len() {
            if component[root] != usize::MAX {
                continue;
            }
            component[root] = root;
            pending.push(root);
            while let Some(cell) = pending.pop() {
                for (_, next) in portals.from(cell) {
                    if component[next] == usize::MAX {
                        component[next] = root;
                        pending.push(next);
                    }
                }
            }
        }
        Ok(PreparedPolyanya {
            prepared,
            portals,
            edges,
            component,
            cells: BoundsTree::new(mesh.cells().iter().map(cell_bounds)),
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
    component: Vec<usize>,
    cells: BoundsTree,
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
        search_intervals(
            self.navmesh(),
            query,
            self.connectivity(starts.as_slice(), goals.as_slice()),
            starts.as_slice(),
            goals.as_slice(),
            Some(&self.edges),
            |cell| self.portals.from(cell),
        )
    }

    fn containing(&self, point: Point2) -> impl Iterator<Item = usize> + '_ {
        self.cells
            .overlapping(WorldBounds::new(point, point))
            .filter(move |&id| self.navmesh().cells()[id].contains_point_inclusive(point))
    }

    fn endpoint_cells(&self, point: Point2) -> EndpointCells {
        let mut cells = EndpointCells::Empty;
        for id in self.containing(point) {
            cells.push(id);
        }
        // The bounds tree visits cells in spatial order, not mesh order.
        if let EndpointCells::Many(ids) = &mut cells {
            ids.sort_unstable();
        }
        cells
    }

    fn connectivity(&self, starts: &[usize], goals: &[usize]) -> NavmeshQueryResult {
        let (&[start_cell], &[goal_cell]) = (starts, goals) else {
            // Component labels alone cannot recover the deterministic BFS
            // witness when either endpoint lies on multiple cells.
            return self.navmesh().query_cells(
                starts.iter().copied(),
                goals.iter().copied(),
                |cell| self.portals.from(cell).map(|(_, neighbor)| neighbor),
            );
        };
        if self.component[start_cell] == self.component[goal_cell] {
            NavmeshQueryResult::Connected {
                start_cell,
                goal_cell,
            }
        } else {
            NavmeshQueryResult::NoPath {
                start_cell,
                goal_cell,
            }
        }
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
        self.containing(point).min()
    }

    fn locate_cells(&self, point: Point2) -> Vec<usize> {
        let mut cells: Vec<_> = self.containing(point).collect();
        cells.sort_unstable();
        cells
    }

    fn query(&self, query: NavmeshQuery) -> NavmeshQueryResult {
        self.connectivity(
            self.endpoint_cells(query.start).as_slice(),
            self.endpoint_cells(query.goal).as_slice(),
        )
    }

    fn cells_connected(&self, start: usize, goal: usize) -> bool {
        self.component
            .get(start)
            .is_some_and(|label| Some(label) == self.component.get(goal))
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

/// Membership tolerates an orientation error, not just a coordinate error.
/// Scaling the cell about an interior point by `1 + tolerance / min_area`
/// relaxes every supporting half-plane by at least that much signed area.
/// Never cull rings without a reliable interior point.
fn cell_bounds(cell: &NavmeshCell) -> WorldBounds {
    let ring = cell.vertices();
    let mut center = Point2::new(0.0, 0.0);
    for v in ring {
        center.x += v.x;
        center.y += v.y;
    }
    center.x /= ring.len() as f64;
    center.y /= ring.len() as f64;
    let bounds = ring_bounds(ring, 0.0);
    let span = (bounds.max.x - bounds.min.x).max(bounds.max.y - bounds.min.y);
    let tolerance = EPSILON + 64.0 * f64::EPSILON * span * span;
    let mut previous = ring[ring.len() - 1];
    let mut area = orientation(previous, ring[0], center);
    for &v in ring {
        let side = orientation(previous, v, center);
        if !side.is_finite() || side.abs() <= tolerance || side.signum() != area.signum() {
            return WorldBounds::new(
                Point2::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
                Point2::new(f64::INFINITY, f64::INFINITY),
            );
        }
        if side.abs() < area.abs() {
            area = side;
        }
        previous = v;
    }
    ring_bounds(ring, EPSILON.max(2.0 * span * tolerance / area.abs()))
}
