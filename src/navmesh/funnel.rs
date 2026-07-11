//! Funnel / string-pull over a navmesh corridor to shorten a seed polyline.
//!
//! After cell-corridor search produces a [`NavmeshCorridor`] and seed points
//! (often portal midpoints or solver waypoints), [`pull_string`] repeatedly drops
//! intermediate vertices when [`Navmesh::segment_is_walkable`] still holds for the
//! shortcut. Used by channel search, TA*, TRA*, and Polyanya after corridor assembly.
//!
//! This is a geometric post-process, not a search: it never expands cells or portals.

use super::corridor::NavmeshCorridor;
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
    let mut deduped = Vec::with_capacity(initial_points.len() + 2);
    deduped.push(corridor.start);
    for point in initial_points {
        if deduped
            .last()
            .is_some_and(|last| points_equal(*last, point))
        {
            continue;
        }
        deduped.push(point);
    }
    if deduped
        .last()
        .is_none_or(|last| !points_equal(*last, corridor.goal))
    {
        deduped.push(corridor.goal);
    }

    let mut taut = Vec::with_capacity(deduped.len());
    for point in deduped {
        while taut.len() >= 2 && navmesh.segment_is_walkable(taut[taut.len() - 2], point) {
            taut.pop();
        }
        taut.push(point);
    }
    taut
}

fn points_equal(a: Point2, b: Point2) -> bool {
    (a.x - b.x).abs() <= 1e-9 && (a.y - b.y).abs() <= 1e-9
}
