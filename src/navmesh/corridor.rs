//! Portal chain along a known cell sequence between start and goal.
//!
//! Built after cell-corridor search; consumed by funnel string-pull to turn a
//! discrete cell path into a continuous polyline through portal endpoints.

use crate::{Navmesh, NavmeshPortal, Point2};

/// Ordered portal crossings and cells linking two navmesh points.
///
/// `cells` is the visited cell sequence; `portals[i]` bridges `cells[i]` and
/// `cells[i + 1]`. Empty cell lists are rejected by constructors.
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshCorridor {
    pub start: Point2,
    pub goal: Point2,
    pub portals: Vec<NavmeshPortal>,
    pub cells: Vec<usize>,
}

impl NavmeshCorridor {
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

    /// Builds the portal chain for adjacent cells in `cells`; returns `None` when empty
    /// or when any consecutive pair lacks a portal.
    #[must_use]
    pub fn from_cells(
        navmesh: &Navmesh,
        start: Point2,
        goal: Point2,
        cells: &[usize],
    ) -> Option<Self> {
        if cells.is_empty() {
            return None;
        }

        let mut portals = Vec::with_capacity(cells.len().saturating_sub(1));
        for window in cells.windows(2) {
            let left = window[0];
            let right = window[1];

            // First matching portal wins when multiple portals connect the same pair.
            let portal = *navmesh.portals().iter().find(|p| {
                (p.left_cell == left && p.right_cell == right)
                    || (p.left_cell == right && p.right_cell == left)
            })?;
            portals.push(portal);
        }

        Some(Self::new(start, goal, portals, cells.to_vec()))
    }
}
