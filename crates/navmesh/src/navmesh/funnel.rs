//! Funnel string-pulling for navmesh routes.
//!
//! A [`NavmeshCorridor`] supplies the endpoints. Routers supply portal midpoints,
//! refined seeds or Polyanya waypoints. Shortcuts use [`Navmesh::segment_is_walkable`]
//! across the whole mesh, not just the cells in the chosen corridor.

use super::{corridor::NavmeshCorridor, points_equal};
use crate::{Navmesh, Point2};

/// Shortens a seed polyline by dropping intermediate points on walkable shortcuts.
///
/// Starts at `corridor.start` and processes `corridor.goal` last. Consecutive
/// points within epsilon collapse to the first, even at the goal. Only shortcuts
/// are checked: use [`Navmesh::path_is_walkable`] to validate the remaining
/// segments and turns before accepting the route.
pub fn pull_string(
    navmesh: &Navmesh,
    corridor: &NavmeshCorridor,
    initial_points: Vec<Point2>,
) -> Vec<Point2> {
    pull_seed(navmesh, corridor, initial_points.into_iter()).0
}

/// Checks the shortened route for a start already located on the mesh.
/// Two points alone do not prove walkability: an empty seed skips shortcut tests.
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
