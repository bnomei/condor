//! Shared broad phase for immutable polygon scenes and prepared navmeshes.
//! Leaves identify input rows. Only the owning geometry predicate can admit
//! a hit; callers that use input order for tie breaking must restore it.

use crate::{Point2, WorldBounds};

/// Bounds a nonempty vertex ring, including the caller's contact tolerance.
///
/// # Panics
///
/// Panics if `vertices` is empty.
pub fn ring_bounds(vertices: &[Point2], padding: f64) -> WorldBounds {
    let mut bounds = WorldBounds::new(vertices[0], vertices[0]);
    for &point in &vertices[1..] {
        extend(&mut bounds, WorldBounds::new(point, point));
    }
    bounds.min.x -= padding;
    bounds.min.y -= padding;
    bounds.max.x += padding;
    bounds.max.y += padding;
    bounds
}

fn extend(bounds: &mut WorldBounds, other: WorldBounds) {
    bounds.min.x = bounds.min.x.min(other.min.x);
    bounds.min.y = bounds.min.y.min(other.min.y);
    bounds.max.x = bounds.max.x.max(other.max.x);
    bounds.max.y = bounds.max.y.max(other.max.y);
}

/// Preorder binary hierarchy. A miss skips the entire subtree without
/// allocating a traversal stack.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundsTree {
    nodes: Vec<Node>,
    // Largest absolute coordinate of any box. Scales the line test's tolerance.
    root_scale: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct Node {
    bounds: WorldBounds,
    // Preorder index after this subtree. For a leaf that is the next node.
    end: u32,
    // Input row. Meaningful only on leaves.
    item: u32,
}

impl BoundsTree {
    /// Splits the longest axis at the median, including for coincident boxes.
    /// Links are stored as `u32` without a check, so inputs must stay below `2^31`
    /// boxes.
    pub fn new(bounds: impl Iterator<Item = WorldBounds>) -> Self {
        let mut rows: Vec<_> = bounds.enumerate().collect();
        let mut tree = Self {
            nodes: Vec::with_capacity(2 * rows.len()),
            root_scale: 0.0,
        };
        if !rows.is_empty() {
            tree.append(&mut rows);
            let b = tree.nodes[0].bounds;
            tree.root_scale = b
                .min
                .x
                .abs()
                .max(b.max.x.abs())
                .max(b.min.y.abs())
                .max(b.max.y.abs());
        }
        tree
    }

    fn append(&mut self, rows: &mut [(usize, WorldBounds)]) {
        let (item, mut bounds) = rows[0];
        for &(_, other) in &rows[1..] {
            extend(&mut bounds, other);
        }
        // Every full binary subtree with n leaves contains 2n - 1 nodes.
        self.nodes.push(Node {
            bounds,
            end: (self.nodes.len() + 2 * rows.len() - 1) as u32,
            item: item as u32,
        });
        if rows.len() == 1 {
            return;
        }
        let mid = rows.len() / 2;
        let split_x = bounds.max.x - bounds.min.x >= bounds.max.y - bounds.min.y;
        let center = |b: WorldBounds| {
            if split_x {
                b.min.x + b.max.x
            } else {
                b.min.y + b.max.y
            }
        };
        rows.select_nth_unstable_by(mid, |a, b| center(a.1).total_cmp(&center(b.1)));
        self.append(&mut rows[..mid]);
        self.append(&mut rows[mid..]);
    }

    /// Yields original row indices in tree order. Touching boxes count, so a
    /// point query includes every candidate on a shared edge or corner.
    pub fn overlapping(&self, query: WorldBounds) -> impl Iterator<Item = usize> + '_ {
        let mut cursor = 0usize;
        std::iter::from_fn(move || {
            while let Some(node) = self.nodes.get(cursor) {
                let b = node.bounds;
                if query.max.x < b.min.x
                    || query.min.x > b.max.x
                    || query.max.y < b.min.y
                    || query.min.y > b.max.y
                {
                    cursor = node.end as usize;
                } else {
                    cursor += 1;
                    if cursor == node.end as usize {
                        return Some(node.item as usize);
                    }
                }
            }
            None
        })
    }

    /// Visits candidate rows for the segment in tree order until `visit` breaks. Every
    /// box within `pad` of the segment on both axes is visited; near misses can be too.
    /// A box is skipped if it misses the segment's bounds or lies on one side of its
    /// line. A non-finite `pad` visits every box.
    #[inline]
    pub fn for_each_overlapping_segment<B>(
        &self,
        start: Point2,
        end: Point2,
        pad: f64,
        mut visit: impl FnMut(usize) -> std::ops::ControlFlow<B>,
    ) -> std::ops::ControlFlow<B> {
        let query = if pad.is_finite() {
            WorldBounds::new(
                Point2::new(start.x.min(end.x) - pad, start.y.min(end.y) - pad),
                Point2::new(start.x.max(end.x) + pad, start.y.max(end.y) + pad),
            )
        } else {
            WorldBounds::new(
                Point2::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
                Point2::new(f64::INFINITY, f64::INFINITY),
            )
        };
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let root_scale = self
            .root_scale
            .max(start.x.abs())
            .max(start.y.abs())
            .max(end.x.abs())
            .max(end.y.abs())
            + pad.abs();
        let abs_dx = dx.abs();
        let abs_dy = dy.abs();
        // Exceeds the rounding of the cross products below, so the line test never
        // drops a touching box. `c0` moves the start point into the thresholds.
        let tol = 1e-9 + 64.0 * f64::EPSILON * (abs_dx + abs_dy) * (root_scale + 1.0);
        let c0 = dy * start.x - dx * start.y;
        let hi_thresh = tol - c0;
        let lo_thresh = -tol - c0;
        let use_sat = pad.is_finite()
            && dx.is_finite()
            && dy.is_finite()
            && hi_thresh.is_finite()
            && lo_thresh.is_finite()
            && (abs_dx + abs_dy) > 0.0;
        let dx_pos = dx >= 0.0;
        let dy_pos = dy >= 0.0;
        let zero_pad = pad == 0.0;

        let nodes = self.nodes.as_slice();
        let mut cursor = 0usize;
        while let Some(node) = nodes.get(cursor) {
            let b = node.bounds;
            if query.max.x < b.min.x
                || query.min.x > b.max.x
                || query.max.y < b.min.y
                || query.min.y > b.max.y
            {
                cursor = node.end as usize;
                continue;
            }
            if use_sat {
                let (x0, x1, y0, y1) = if zero_pad {
                    (b.min.x, b.max.x, b.min.y, b.max.y)
                } else {
                    (b.min.x - pad, b.max.x + pad, b.min.y - pad, b.max.y + pad)
                };
                let (py_lo, py_hi) = if dx_pos { (y0, y1) } else { (y1, y0) };
                let (px_lo, px_hi) = if dy_pos { (x1, x0) } else { (x0, x1) };
                if dx * py_lo - dy * px_lo > hi_thresh || dx * py_hi - dy * px_hi < lo_thresh {
                    cursor = node.end as usize;
                    continue;
                }
            }
            cursor += 1;
            if cursor == node.end as usize {
                visit(node.item as usize)?;
            }
        }
        std::ops::ControlFlow::Continue(())
    }

    /// Iterator form of [`Self::for_each_overlapping_segment`], with the same
    /// guarantee. Rounding can admit different near misses.
    pub fn overlapping_segment(
        &self,
        start: Point2,
        end: Point2,
        pad: f64,
    ) -> impl Iterator<Item = usize> + '_ {
        let query = if pad.is_finite() {
            WorldBounds::new(
                Point2::new(start.x.min(end.x) - pad, start.y.min(end.y) - pad),
                Point2::new(start.x.max(end.x) + pad, start.y.max(end.y) + pad),
            )
        } else {
            WorldBounds::new(
                Point2::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
                Point2::new(f64::INFINITY, f64::INFINITY),
            )
        };
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let root_scale = self
            .root_scale
            .max(start.x.abs())
            .max(start.y.abs())
            .max(end.x.abs())
            .max(end.y.abs())
            + pad.abs();
        let abs_dx = dx.abs();
        let abs_dy = dy.abs();
        let tol = 1e-9 + 64.0 * f64::EPSILON * (abs_dx + abs_dy) * (root_scale + 1.0);
        let use_sat = pad.is_finite()
            && dx.is_finite()
            && dy.is_finite()
            && tol.is_finite()
            && (abs_dx + abs_dy) > 0.0;
        let dx_pos = dx >= 0.0;
        let dy_pos = dy >= 0.0;

        let mut cursor = 0usize;
        std::iter::from_fn(move || {
            while let Some(node) = self.nodes.get(cursor) {
                let b = node.bounds;
                if query.max.x < b.min.x
                    || query.min.x > b.max.x
                    || query.max.y < b.min.y
                    || query.min.y > b.max.y
                {
                    cursor = node.end as usize;
                    continue;
                }
                if use_sat {
                    let x0 = b.min.x - pad;
                    let x1 = b.max.x + pad;
                    let y0 = b.min.y - pad;
                    let y1 = b.max.y + pad;
                    let (py_lo, py_hi) = if dx_pos { (y0, y1) } else { (y1, y0) };
                    let (px_lo, px_hi) = if dy_pos { (x1, x0) } else { (x0, x1) };
                    let f_min = dx * (py_lo - start.y) - dy * (px_lo - start.x);
                    let f_max = dx * (py_hi - start.y) - dy * (px_hi - start.x);
                    if f_min > tol || f_max < -tol {
                        cursor = node.end as usize;
                        continue;
                    }
                }
                cursor += 1;
                if cursor == node.end as usize {
                    return Some(node.item as usize);
                }
            }
            None
        })
    }
}
