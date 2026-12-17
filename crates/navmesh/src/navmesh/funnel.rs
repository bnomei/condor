//! Funnel / string-pull over a navmesh corridor to shorten a seed polyline.
//!
//! # Role
//!
//! Shared geometric post-process for every public navmesh router. After cell
//! search yields a [`NavmeshCorridor`] and seed points (portal midpoints, TRA*
//! waypoint-DB seeds, or Polyanya waypoints), [`pull_string`] drops intermediate
//! vertices while [`Navmesh::segment_is_walkable`] still holds. It never expands
//! cells or portals and does not re-plan the corridor—only tautens the seed
//! polyline inside the existing channel.

use super::{corridor::NavmeshCorridor, points_equal};
use crate::{Navmesh, Point2};

/// Tautens `initial_points` inside `corridor` using navmesh segment walkability.
///
/// Forces the polyline to begin at `corridor.start` and end at `corridor.goal`,
/// deduplicating consecutive equal points. For each remaining vertex, pops prior
/// vertices while the segment from the second-to-last kept point to the candidate
/// stays walkable. Does not re-verify that intermediates stay inside `corridor.cells`
/// beyond what [`Navmesh::segment_is_walkable`] already enforces on the mesh.
pub fn pull_string(
    navmesh: &Navmesh,
    corridor: &NavmeshCorridor,
    initial_points: Vec<Point2>,
) -> Vec<Point2> {
    pull_seed(navmesh, corridor, initial_points.into_iter()).0
}

pub(crate) fn pull_walkable_seed(
    navmesh: &Navmesh,
    corridor: &NavmeshCorridor,
    seed: impl ExactSizeIterator<Item = Point2>,
) -> Option<Vec<Point2>> {
    let (points, direct_checked) = pull_seed(navmesh, corridor, seed);
    (direct_checked || points.len() < 2 || navmesh.path_is_walkable(&points)).then_some(points)
}

fn pull_seed(
    navmesh: &Navmesh,
    corridor: &NavmeshCorridor,
    seed: impl ExactSizeIterator<Item = Point2>,
) -> (Vec<Point2>, bool) {
    let mut taut = Vec::with_capacity(seed.len() + 2);
    taut.push(corridor.start);
    let mut direct_checked = false;
    for point in seed.chain([corridor.goal]) {
        if taut.last().is_some_and(|&last| points_equal(last, point)) {
            continue;
        }
        direct_checked = false;
        while taut.len() >= 2 && navmesh.segment_is_walkable(taut[taut.len() - 2], point) {
            taut.pop();
            // Popping the final intermediate point proves the entire two-point path.
            direct_checked = taut.len() == 1;
        }
        taut.push(point);
    }
    (taut, direct_checked)
}
