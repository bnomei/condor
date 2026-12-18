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
/// allocating a traversal stack, even for all-pairs visibility queries.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundsTree {
    nodes: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq)]
struct Node {
    bounds: WorldBounds,
    end: usize,
    item: usize,
}

impl BoundsTree {
    /// Splits the longest axis at the median, including for coincident boxes.
    pub fn new(bounds: impl Iterator<Item = WorldBounds>) -> Self {
        let mut rows: Vec<_> = bounds.enumerate().collect();
        let mut tree = Self {
            nodes: Vec::with_capacity(2 * rows.len()),
        };
        if !rows.is_empty() {
            tree.append(&mut rows);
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
            end: self.nodes.len() + 2 * rows.len() - 1,
            item,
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
        let mut cursor = 0;
        std::iter::from_fn(move || {
            while let Some(node) = self.nodes.get(cursor) {
                let b = node.bounds;
                if query.max.x < b.min.x
                    || query.min.x > b.max.x
                    || query.max.y < b.min.y
                    || query.min.y > b.max.y
                {
                    cursor = node.end;
                } else {
                    cursor += 1;
                    if cursor == node.end {
                        return Some(node.item);
                    }
                }
            }
            None
        })
    }
}
