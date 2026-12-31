//! Resolves the portal chain for a chosen cell sequence before [string pulling](super::funnel).

use crate::{Navmesh, NavmeshPortal, Point2};

/// Ordered portal crossings and cells linking two navmesh points.
///
/// [`Self::from_cells`] records one portal per consecutive cell pair. The
/// indices and copied portals refer to the source snapshot. Resolve them
/// again if availability changes, since remaining cells may be renumbered.
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshCorridor {
    /// Continuous path start (expected in the first cell).
    pub start: Point2,
    /// Continuous path goal (expected in the last cell).
    pub goal: Point2,
    /// Ordered portal chain; `portals[i]` bridges `cells[i]` → `cells[i + 1]`.
    pub portals: Vec<NavmeshPortal>,
    /// Ordered cell indices from start cell through goal cell.
    pub cells: Vec<usize>,
}

impl NavmeshCorridor {
    /// Assembles a corridor without checking portal/cell consistency.
    ///
    /// Prefer [`Self::from_cells`] when the cell sequence comes from search over a mesh.
    #[must_use]
    pub fn new(
        start: Point2,
        goal: Point2,
        portals: Vec<NavmeshPortal>,
        cells: Vec<usize>,
    ) -> Self {
        Self {
            start,
            goal,
            portals,
            cells,
        }
    }

    /// Resolves the portal chain for consecutive cells in `cells`.
    ///
    /// Returns `None` for an empty sequence or a missing portal. For parallel
    /// openings the first in mesh order wins, as in [`super::PreparedNavmesh::portal_between`].
    /// The caller must supply valid cell indices and check endpoint membership.
    #[must_use]
    pub fn from_cells(
        navmesh: &Navmesh,
        start: Point2,
        goal: Point2,
        cells: &[usize],
    ) -> Option<Self> {
        Self::from_cells_with(start, goal, cells, |left, right| {
            navmesh
                .portals()
                .iter()
                .find(|p| {
                    (p.left_cell == left && p.right_cell == right)
                        || (p.left_cell == right && p.right_cell == left)
                })
                .copied()
        })
    }

    pub(crate) fn from_cells_with(
        start: Point2,
        goal: Point2,
        cells: &[usize],
        portal_between: impl FnMut(usize, usize) -> Option<NavmeshPortal>,
    ) -> Option<Self> {
        Self::from_owned_cells_with(start, goal, cells.to_vec(), portal_between)
    }

    pub(crate) fn from_owned_cells_with(
        start: Point2,
        goal: Point2,
        cells: Vec<usize>,
        mut portal_between: impl FnMut(usize, usize) -> Option<NavmeshPortal>,
    ) -> Option<Self> {
        if cells.is_empty() {
            return None;
        }

        let mut portals = Vec::with_capacity(cells.len().saturating_sub(1));
        for window in cells.windows(2) {
            portals.push(portal_between(window[0], window[1])?);
        }

        Some(Self::new(start, goal, portals, cells))
    }
}
