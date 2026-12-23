//! Funnel string-pulling for navmesh routes.
//!
//! A [`NavmeshCorridor`] supplies the endpoints. Routers supply portal midpoints
//! or refined seeds. Shortcuts use [`Navmesh::segment_is_walkable`]
//! across the whole mesh, not just the cells in the chosen corridor.
//!
//! When every seed point lies on its own portal, a visibility wedge through the
//! corridor can accept a shortcut first. It never rejects one: a shortcut the
//! wedge cannot prove still gets the mesh-wide test.

use super::{WalkAccel, corridor::NavmeshCorridor, orientation, points_equal};
use crate::{Navmesh, NavmeshPortal, Point2};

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
    let mut parameters = Vec::new();
    pull_seed(
        navmesh,
        corridor,
        initial_points.into_iter(),
        false,
        None,
        &mut parameters,
    )
    .0
}

/// [`pull_string`] with an optional index. The flag is `true` when the result is
/// a two-point route that already passed the segment test.
pub(crate) fn pull_seed_with_status(
    navmesh: &Navmesh,
    corridor: &NavmeshCorridor,
    seed: impl ExactSizeIterator<Item = Point2>,
    seed_on_portals: bool,
    accel: Option<&WalkAccel<'_>>,
    parameters: &mut Vec<f64>,
) -> (Vec<Point2>, bool) {
    pull_seed(navmesh, corridor, seed, seed_on_portals, accel, parameters)
}

/// Checks the shortened route for a start already located on the mesh.
/// Two points alone do not prove walkability: an empty seed skips shortcut tests.
pub(crate) fn pull_walkable_seed_with(
    navmesh: &Navmesh,
    corridor: &NavmeshCorridor,
    seed: impl ExactSizeIterator<Item = Point2>,
    seed_on_portals: bool,
    accel: Option<&WalkAccel<'_>>,
    parameters: &mut Vec<f64>,
) -> Option<Vec<Point2>> {
    let (points, direct_checked) =
        pull_seed(navmesh, corridor, seed, seed_on_portals, accel, parameters);
    (direct_checked
        || points.len() < 2
        || navmesh.path_is_walkable_with(&points, accel, parameters))
    .then_some(points)
}

/// Directions from `anchor` that pass through every portal seen so far.
///
/// Extending the wedge by one portal takes constant time. It accepts only targets
/// inside the wedge by a margin of `1e-6`, far more than `EPSILON`. A narrower
/// wedge or a touched corner proves nothing, and the caller tests the segment.
/// Every corridor cell must satisfy [`crate::NavmeshCell::crossings_are_exact`].
struct CorridorWedge {
    /// First portal beyond `anchor`.
    anchor_step: usize,
    anchor: Point2,
    /// First portal the wedge does not include yet.
    end_portal: usize,
    /// Right boundary ray from `anchor` (`cross(right, left) > 0`).
    rx: f64,
    ry: f64,
    r_len: f64,
    /// Left boundary ray from `anchor` (`cross(right, left) > 0`).
    lx: f64,
    ly: f64,
    l_len: f64,
    /// Cleared for good by the first portal that cannot extend the wedge.
    valid: bool,
}

impl CorridorWedge {
    fn new(anchor_step: usize, anchor: Point2) -> Self {
        Self {
            anchor_step,
            anchor,
            end_portal: anchor_step,
            rx: 0.0,
            ry: 0.0,
            r_len: 0.0,
            lx: 0.0,
            ly: 0.0,
            l_len: 0.0,
            valid: true,
        }
    }

    /// Advances the wedge through `portals[self.end_portal..target_end]` and
    /// tests whether `[anchor, target]` passes strictly through all of them.
    /// Later calls on the same wedge must not pass a smaller `target_end`.
    fn certifies(&mut self, portals: &[NavmeshPortal], target_end: usize, target: Point2) -> bool {
        if !self.valid || target_end <= self.anchor_step {
            return false;
        }
        // Skip leading portals that still contain `anchor` (e.g., after corner refinement
        // snaps consecutive portal seeds to a shared portal vertex); `anchor` already lies
        // on both cells of such a portal.
        while self.end_portal == self.anchor_step && self.anchor_step < target_end {
            let p = &portals[self.anchor_step];
            if points_equal(p.start, self.anchor) || points_equal(p.end, self.anchor) {
                self.anchor_step += 1;
                self.end_portal += 1;
            } else {
                break;
            }
        }
        if target_end <= self.anchor_step {
            return false;
        }
        while self.end_portal < target_end {
            let p = &portals[self.end_portal];
            let ax = p.start.x - self.anchor.x;
            let ay = p.start.y - self.anchor.y;
            let bx = p.end.x - self.anchor.x;
            let by = p.end.y - self.anchor.y;
            let c = ax * by - ay * bx;
            if c.abs() <= 1e-6 {
                self.valid = false;
                return false;
            }
            let (prx, pry, plx, ply) = if c > 0.0 {
                (ax, ay, bx, by)
            } else {
                (bx, by, ax, ay)
            };
            // Verify forward ordering against the previous portal so a folding
            // corridor cannot pass the angular cone behind an earlier portal.
            if self.end_portal > self.anchor_step {
                let prev_p = &portals[self.end_portal - 1];
                let pdx = prev_p.end.x - prev_p.start.x;
                let pdy = prev_p.end.y - prev_p.start.y;
                let prev_len = (pdx * pdx + pdy * pdy).sqrt();
                let o_anchor = orientation(prev_p.start, prev_p.end, self.anchor);
                let cur_mid = Point2::new(0.5 * (p.start.x + p.end.x), 0.5 * (p.start.y + p.end.y));
                let o_cur = orientation(prev_p.start, prev_p.end, cur_mid);
                if o_anchor.abs() <= 1e-6 * prev_len
                    || o_cur.abs() <= 1e-6 * prev_len
                    || o_anchor.is_sign_positive() == o_cur.is_sign_positive()
                {
                    self.valid = false;
                    return false;
                }
            }
            let pr_len = (prx * prx + pry * pry).sqrt();
            let pl_len = (plx * plx + ply * ply).sqrt();
            if self.end_portal == self.anchor_step {
                self.rx = prx;
                self.ry = pry;
                self.r_len = pr_len;
                self.lx = plx;
                self.ly = ply;
                self.l_len = pl_len;
            } else {
                // Ensure the two (< 180 deg) cones actually overlap before intersecting.
                if prx * self.ly - pry * self.lx <= 1e-6 * pr_len * self.l_len
                    || self.rx * ply - self.ry * plx <= 1e-6 * self.r_len * pl_len
                {
                    self.valid = false;
                    return false;
                }
                if self.rx * pry - self.ry * prx > 0.0 {
                    self.rx = prx;
                    self.ry = pry;
                    self.r_len = pr_len;
                }
                if plx * self.ly - ply * self.lx > 0.0 {
                    self.lx = plx;
                    self.ly = ply;
                    self.l_len = pl_len;
                }
                if self.rx * self.ly - self.ry * self.lx <= 1e-6 * self.r_len * self.l_len {
                    self.valid = false;
                    return false;
                }
            }
            self.end_portal += 1;
        }

        // Verify `anchor` and `target` lie strictly on opposite sides of the final portal.
        let last_p = &portals[target_end - 1];
        let ldx = last_p.end.x - last_p.start.x;
        let ldy = last_p.end.y - last_p.start.y;
        let p_len = (ldx * ldx + ldy * ldy).sqrt();
        let o_anchor = orientation(last_p.start, last_p.end, self.anchor);
        let o_target = orientation(last_p.start, last_p.end, target);
        if o_anchor.abs() <= 1e-6 * p_len
            || o_target.abs() <= 1e-6 * p_len
            || o_anchor.is_sign_positive() == o_target.is_sign_positive()
        {
            return false;
        }
        // Verify ray `anchor -> target` lies strictly inside the angular wedge.
        let dx = target.x - self.anchor.x;
        let dy = target.y - self.anchor.y;
        let d_len = (dx * dx + dy * dy).sqrt();
        if d_len <= 1e-6 {
            return false;
        }
        let cr = self.rx * dy - self.ry * dx;
        let cl = dx * self.ly - dy * self.lx;
        cr > 1e-6 * self.r_len * d_len && cl > 1e-6 * self.l_len * d_len
    }
}

/// Shared string pull. `seed_on_portals` promises that seed point `i` lies on
/// `corridor.portals[i]`, which allows wedges and gives the segment test a cell
/// for each endpoint. The returned flag is described on [`pull_seed_with_status`].
fn pull_seed(
    navmesh: &Navmesh,
    corridor: &NavmeshCorridor,
    seed: impl ExactSizeIterator<Item = Point2>,
    seed_on_portals: bool,
    accel: Option<&WalkAccel<'_>>,
    parameters: &mut Vec<f64>,
) -> (Vec<Point2>, bool) {
    let seed_len = seed.len();
    let aligned_corridor = seed_on_portals
        && seed_len == corridor.portals.len()
        && corridor.cells.len() == corridor.portals.len() + 1
        && corridor
            .cells
            .iter()
            .all(|&cell| navmesh.cells()[cell].crossings_are_exact());

    let mut taut = Vec::with_capacity(seed_len + 2);
    taut.push(corridor.start);
    let mut taut_steps = if aligned_corridor {
        let mut v = Vec::with_capacity(seed_len + 2);
        v.push(0usize);
        v
    } else {
        Vec::new()
    };
    let mut taut_wedges = if aligned_corridor {
        let mut v = Vec::with_capacity(seed_len + 2);
        v.push(CorridorWedge::new(0, corridor.start));
        v
    } else {
        Vec::new()
    };
    let mut direct_checked = false;

    for (iter_idx, point) in seed.chain([corridor.goal]).enumerate() {
        if taut.last().is_some_and(|&last| points_equal(last, point)) {
            continue;
        }
        let point_step = iter_idx + 1;
        let end_hint = if aligned_corridor {
            let cell_idx = if iter_idx < corridor.portals.len() {
                corridor.cells[iter_idx]
            } else {
                *corridor.cells.last().expect("corridor has goal cell")
            };
            Some(cell_idx)
        } else {
            None
        };

        direct_checked = false;
        while taut.len() >= 2 {
            let anchor_idx = taut.len() - 2;
            let anchor = taut[anchor_idx];
            let walkable = if aligned_corridor {
                let anchor_step = taut_steps[anchor_idx];
                let target_end = point_step - 1;
                let certified = if target_end > anchor_step {
                    taut_wedges[anchor_idx].certifies(&corridor.portals, target_end, point)
                } else {
                    false
                };
                if certified {
                    true
                } else {
                    let start_hint =
                        Some(corridor.cells[anchor_step.min(corridor.cells.len() - 1)]);
                    navmesh.segment_is_walkable_with_hints(
                        anchor, point, start_hint, end_hint, accel, parameters,
                    )
                }
            } else {
                navmesh.segment_is_walkable_with(anchor, point, accel, parameters)
            };

            if walkable {
                taut.pop();
                if aligned_corridor {
                    taut_steps.pop();
                    taut_wedges.pop();
                }
                // Popping the final intermediate point proves the entire two-point path.
                direct_checked = taut.len() == 1;
            } else {
                break;
            }
        }
        taut.push(point);
        if aligned_corridor {
            taut_steps.push(point_step);
            taut_wedges.push(CorridorWedge::new(point_step, point));
        }
    }
    (taut, direct_checked)
}
