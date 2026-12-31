//! Continuous interval search on Condor's convex cells, following [Cui, Harabor
//! and Grastien (2017), §§3.1–3.4](https://www.ijcai.org/proceedings/2017/0070.pdf).
//!
//! A root is the start or the last turn on a path. An interval is the part of
//! one directed portal visible from that root. Portals need not span an edge:
//! even two openings between the same cells have independent search states.
//! Use [`PolyanyaBuilder`] to reuse geometry and connectivity across searches.

mod prepared;
pub use prepared::{PolyanyaBuilder, PreparedPolyanya};

use std::{cmp::Reverse, collections::BinaryHeap, num::NonZeroU32};

use condor_core::BudgetWatch;

use crate::navmesh::{
    ENDPOINT_PROBE_PARAMETER, EPSILON, EndpointCells, interpolate_segment, orientation,
    point_on_segment, points_equal, search_found, search_not_found,
};
use crate::{
    Navmesh, NavmeshPathfinder, NavmeshPortal, NavmeshQuery, NavmeshQueryResult,
    NavmeshSearchError, NavmeshSearchResult, Point2, PolygonPath,
};

/// One-shot Euclidean routing on a validated static [`Navmesh`] (`polyanya` feature).
///
/// Call [`Navmesh::validate`] before searching. For repeated queries on the
/// same mesh, [`PolyanyaBuilder`] validates once and retains the indexes.
/// Both solvers search the original `f64` portals, including partial openings.
///
/// Endpoint lookup and connectivity run before the budget starts. Disconnected
/// endpoints return `NoPath` with zero visits. Otherwise the start counts as
/// one expansion, followed by each interval removed from the queue, including
/// the goal. A route within one cell needs only the start expansion.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Polyanya;

impl NavmeshPathfinder for Polyanya {
    fn name(&self) -> &'static str {
        "polyanya"
    }

    fn search(&self, mesh: &Navmesh, query: NavmeshQuery) -> NavmeshSearchResult {
        // Above this cutoff, connectivity and interval expansion share a
        // per-query index. A same-cell query need not build it.
        if mesh.portals().len() <= 16 {
            return search_online(mesh, query, |cell| {
                mesh.portals()
                    .iter()
                    .enumerate()
                    .filter_map(move |(id, edge)| {
                        edge.other_cell(cell).map(|neighbor| (id, neighbor))
                    })
            });
        }
        let index = std::cell::OnceCell::new();
        search_online(mesh, query, |cell| {
            index.get_or_init(|| PortalIndex::new(mesh)).from(cell)
        })
    }
}

fn search_online<I: Iterator<Item = (usize, usize)>>(
    mesh: &Navmesh,
    query: NavmeshQuery,
    links: impl Fn(usize) -> I,
) -> NavmeshSearchResult {
    // Connectivity consumes both iterators before interval search needs the
    // full endpoint sets. Invalid or shared cells can return early.
    let mut starts = EndpointCells::Empty;
    let mut goals = EndpointCells::Empty;
    let connectivity = mesh.query_cells(
        mesh.containing_cells(query.start)
            .inspect(|&id| starts.push(id)),
        mesh.containing_cells(query.goal)
            .inspect(|&id| goals.push(id)),
        |cell| links(cell).map(|(_, neighbor)| neighbor),
    );
    search_intervals(
        mesh,
        query,
        connectivity,
        starts.as_slice(),
        goals.as_slice(),
        None,
        None,
        links,
    )
}

/// Shared search for online and prepared queries. Connectivity proves that
/// some pair is reachable, but the cheapest route can use a different pair.
/// Supply all containing cells in mesh order: source order breaks queue ties
/// and the goal test uses binary search. `edges` indexes supporting cell edges
/// for the corridor check; `prepared` supplies the fallback walkability indexes.
#[allow(clippy::too_many_arguments)]
fn search_intervals<I: Iterator<Item = (usize, usize)>>(
    mesh: &Navmesh,
    query: NavmeshQuery,
    connectivity: NavmeshQueryResult,
    sources: &[usize],
    goals: &[usize],
    edges: Option<&[[usize; 2]]>,
    prepared: Option<&crate::StaticPreparedNavmesh>,
    links: impl Fn(usize) -> I,
) -> NavmeshSearchResult {
    let NavmeshQuery {
        start,
        goal,
        budget,
    } = query;
    let same_cell = match connectivity {
        NavmeshQueryResult::InvalidStart => {
            return Err(NavmeshSearchError::InvalidStart { point: start });
        }
        NavmeshQueryResult::InvalidGoal => {
            return Err(NavmeshSearchError::InvalidGoal { point: goal });
        }
        NavmeshQueryResult::NoPath { .. } => return search_not_found(0),
        NavmeshQueryResult::Connected {
            start_cell,
            goal_cell,
        } => start_cell == goal_cell,
    };
    let watch = BudgetWatch::start(budget);
    watch.check(0)?;
    if same_cell {
        let points = if points_equal(start, goal) {
            vec![start]
        } else {
            vec![start, goal]
        };
        return search_found(
            PolygonPath::from_points(points).expect("start is present"),
            1,
        );
    }

    let mut frontier = Frontier {
        goal,
        queue: BinaryHeap::new(),
        nodes: Vec::with_capacity(mesh.portals().len().min(64)),
        heads: vec![None; mesh.portals().len() * 2],
    };
    let portals = mesh.portals();
    for &source in sources {
        for (portal, cell) in links(source) {
            let p = &portals[portal];
            let side = usize::from(cell == p.right_cell);
            frontier.push(
                Node {
                    portal: portal as u32,
                    cell: cell as u32,
                    root: start,
                    cost: 0.0,
                    interval: Interval::full(p),
                    parent: None,
                },
                portal * 2 + side,
            );
        }
    }

    let mut visited = 1;
    while let Some(Reverse((_, index))) = frontier.queue.pop() {
        watch.check(visited)?;
        visited += 1;
        let node = frontier.nodes[index.slot()].0;
        let node_cell = node.cell as usize;
        if goals.binary_search(&node_cell).is_ok() {
            let points = frontier.path(index);
            if frontier.walk_corridor(mesh, index, &points, edges)
                || path_is_walkable_fallback(mesh, &points, prepared)
            {
                return search_found(
                    PolygonPath::from_points(points).expect("start is present"),
                    visited,
                );
            }
            continue;
        }

        let entry = &portals[node.portal as usize];
        let prev_cell = entry.other_cell(node_cell);
        for (portal, cell) in links(node_cell) {
            // Convexity permits a direct segment between exit and re-entry
            // points in the previous cell, so an immediate return is unnecessary.
            if prev_cell == Some(cell) {
                continue;
            }
            let exit_portal = &portals[portal];
            let bucket = portal * 2 + usize::from(cell == exit_portal.right_cell);
            let full = Interval::full(exit_portal);
            let (visible, turns) = node.interval.project(node.root, full);
            if let Some(interval) = visible {
                frontier.push(
                    Node {
                        portal: portal as u32,
                        cell: cell as u32,
                        interval,
                        parent: Some(index),
                        ..node
                    },
                    bucket,
                );
            }
            // A projected cut inside an opening cannot force a turn.
            for (turn, root) in turns.into_iter().zip([node.interval.a, node.interval.b]) {
                if turn && (root == entry.start || root == entry.end) {
                    frontier.push(
                        Node {
                            portal: portal as u32,
                            cell: cell as u32,
                            interval: full,
                            root,
                            cost: node.cost + node.root.distance_to(root),
                            parent: Some(index),
                        },
                        bucket,
                    );
                }
            }
        }
    }
    search_not_found(visited)
}

#[cold]
fn path_is_walkable_fallback(
    mesh: &Navmesh,
    points: &[Point2],
    prepared: Option<&crate::StaticPreparedNavmesh>,
) -> bool {
    let accel = prepared.map(crate::StaticPreparedNavmesh::walk_accel);
    mesh.path_is_walkable_with(points, accel.as_ref(), &mut Vec::new())
}

/// Portal IDs shared by connectivity and interval expansion. Rows
/// preserve mesh order, including parallel openings between the same cells.
#[derive(Debug, Clone, PartialEq)]
struct PortalIndex {
    offsets: Vec<usize>,
    links: Vec<(usize, usize)>,
}

impl PortalIndex {
    fn new(mesh: &Navmesh) -> Self {
        let mut offsets = vec![0; mesh.cells().len() + 1];
        for portal in mesh.portals() {
            offsets[portal.left_cell] += 1;
            offsets[portal.right_cell] += 1;
        }
        for cell in 1..offsets.len() {
            offsets[cell] += offsets[cell - 1];
        }
        // Fill backwards so each row's end cursor becomes its start offset.
        let mut links = vec![(0, 0); 2 * mesh.portals().len()];
        for (index, portal) in mesh.portals().iter().enumerate().rev() {
            let (a, b) = (portal.left_cell, portal.right_cell);
            for (from, to) in [(a, b), (b, a)] {
                offsets[from] -= 1;
                links[offsets[from]] = (index, to);
            }
        }
        Self { offsets, links }
    }

    fn from(&self, cell: usize) -> impl Iterator<Item = (usize, usize)> {
        self.links[self.offsets[cell]..self.offsets[cell + 1]]
            .iter()
            .copied()
    }
}

/// One-based so an optional parent or dominance link fits in 4 bytes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct NodeId(NonZeroU32);

impl NodeId {
    #[inline(always)]
    fn slot(self) -> usize {
        self.0.get() as usize - 1
    }
}

/// A visible interval entering `cell` through `portal`. The accumulated cost
/// ends at `root`; the queue estimate accounts for crossing the interval.
#[derive(Clone, Copy)]
struct Node {
    portal: u32,
    cell: u32,
    interval: Interval,
    root: Point2,
    cost: f64,
    parent: Option<NodeId>,
}

/// The arena retains parent links for reconstruction and chains all labels
/// on each directed portal side for dominance checks. Queue ties follow insertion order.
struct Frontier {
    goal: Point2,
    queue: BinaryHeap<Reverse<(u64, NodeId)>>,
    /// Each label with the previous one on the same portal side.
    nodes: Vec<(Node, Option<NodeId>)>,
    /// Newest label per portal side, at `portal * 2 + side`. Side 1 enters the
    /// portal's right cell.
    heads: Vec<Option<NodeId>>,
}

impl Frontier {
    /// Queues `node` unless a label from the same root covers its interval at no
    /// greater cost. `bucket` is the portal side that indexes `heads`.
    fn push(&mut self, node: Node, bucket: usize) {
        let head = &mut self.heads[bucket];
        let mut cursor = *head;
        while let Some(index) = cursor {
            let (old, next) = &self.nodes[index.slot()];
            if old.cell == node.cell
                && old.root == node.root
                && old.cost <= node.cost
                && old.interval.covers(node.interval)
            {
                return;
            }
            cursor = *next;
        }
        let (remaining, _) = node.interval.to_goal(node.root, self.goal);
        self.nodes.push((node, *head));
        let index = NodeId(
            NonZeroU32::new(u32::try_from(self.nodes.len()).expect("polyanya node count fits u32"))
                .expect("just pushed a node"),
        );
        *head = Some(index);
        // IEEE bits sort in numeric order for nonnegative distances.
        self.queue
            .push(Reverse(((node.cost + remaining).to_bits(), index)));
    }

    fn path(&self, index: NodeId) -> Vec<Point2> {
        let mut node = self.nodes[index.slot()].0;
        let mut points = Vec::with_capacity(4);
        points.push(self.goal);
        if let (_, Some(turn)) = node.interval.to_goal(node.root, self.goal) {
            points.push(turn);
        }
        while let Some(parent) = node.parent {
            let previous = self.nodes[parent.slot()].0;
            let end = *points.last().expect("goal is present");
            if node.root != previous.root {
                points.push(node.root);
            } else {
                // Keep an explicit crossing even on a straight line when the
                // path passes through two portals at the same vertex.
                for corner in [node.interval.a, node.interval.b] {
                    if (corner == previous.interval.a || corner == previous.interval.b)
                        && corner != node.root
                        && corner != end
                        && point_on_segment(corner, node.root, end)
                    {
                        points.push(corner);
                    }
                }
            }
            node = previous;
        }
        points.push(node.root);
        points.reverse();
        points
    }

    /// Walk the actual openings backwards from the goal. Consecutive crossings
    /// bound a segment in one convex cell. A missed or ambiguous crossing is
    /// inconclusive: the general validator also handles overlaps and chains of
    /// portals meeting at a single explicit waypoint.
    fn walk_corridor(
        &self,
        mesh: &Navmesh,
        index: NodeId,
        points: &[Point2],
        edges: Option<&[[usize; 2]]>,
    ) -> bool {
        let mut leg = points.len() - 1;
        let mut until = 1.0;
        let mut cursor = Some(index);
        while let Some(id) = cursor {
            let node = &self.nodes[id.slot()].0;
            let node_portal = node.portal as usize;
            let node_cell = node.cell as usize;
            let portal = &mesh.portals()[node_portal];
            let before = portal.other_cell(node_cell).expect("incident portal");
            let start = points[leg - 1];
            let end = points[leg];
            if leg > 1 && (start == portal.start || start == portal.end) {
                let outgoing = interpolate_segment(start, end, ENDPOINT_PROBE_PARAMETER);
                if !mesh.cells()[node_cell].contains_point_inclusive(outgoing)
                    || (until == 1.0 && !mesh.cells()[node_cell].contains_point_inclusive(end))
                {
                    return false;
                }
                // Consume a fan of consecutive portals sharing the same explicit waypoint.
                // Leave it to the general validator where rounding could change its answer.
                let mut entry_cell = before;
                let mut next_cursor = node.parent;
                while let Some(parent_id) = next_cursor {
                    let parent_node = &self.nodes[parent_id.slot()].0;
                    if parent_node.cell as usize != entry_cell
                        || !mesh.cells()[entry_cell].crossings_are_exact()
                    {
                        break;
                    }
                    let parent_portal = &mesh.portals()[parent_node.portal as usize];
                    if start != parent_portal.start && start != parent_portal.end {
                        break;
                    }
                    entry_cell = parent_portal
                        .other_cell(entry_cell)
                        .expect("incident portal");
                    next_cursor = parent_node.parent;
                }
                let incoming =
                    interpolate_segment(points[leg - 2], start, 1.0 - ENDPOINT_PROBE_PARAMETER);
                if !mesh.cells()[entry_cell].contains_point_inclusive(incoming) {
                    return false;
                }
                leg -= 1;
                until = 1.0;
                cursor = next_cursor;
                continue;
            } else {
                let a = orientation(start, end, portal.start);
                let b = orientation(start, end, portal.end);
                if a.abs() <= EPSILON
                    || b.abs() <= EPSILON
                    || a.is_sign_positive() == b.is_sign_positive()
                {
                    return false;
                }
                let crossing = |cell: usize| {
                    let edge =
                        edges.map(|rows| rows[node_portal][usize::from(cell == portal.right_cell)]);
                    mesh.cells()[cell].portal_crossing(start, end, portal, edge)
                };
                let Some(exit) = crossing(before) else {
                    return false;
                };
                let Some(entry) = crossing(node_cell) else {
                    return false;
                };
                if (entry - exit).abs() > EPSILON
                    || exit <= ENDPOINT_PROBE_PARAMETER
                    || entry >= until - ENDPOINT_PROBE_PARAMETER
                    || (until == 1.0
                        && !mesh.cells()[node_cell]
                            .contains_point_inclusive(interpolate_segment(start, end, 1.0)))
                {
                    return false;
                }
                until = exit;
            }
            cursor = node.parent;
        }
        leg == 1
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Interval {
    a: Point2,
    b: Point2,
}

impl Interval {
    fn full(portal: &NavmeshPortal) -> Self {
        Self {
            a: portal.start,
            b: portal.end,
        }
    }

    #[inline(always)]
    fn covers(self, other: Self) -> bool {
        let min_x = self.a.x.min(self.b.x);
        let max_x = self.a.x.max(self.b.x);
        let min_y = self.a.y.min(self.b.y);
        let max_y = self.a.y.max(self.b.y);
        other.a.x >= min_x
            && other.a.x <= max_x
            && other.a.y >= min_y
            && other.a.y <= max_y
            && other.b.x >= min_x
            && other.b.x <= max_x
            && other.b.y >= min_y
            && other.b.y <= max_y
    }

    /// Clip an exit to the wedge between the rays through the entry. Only a
    /// ray that cuts off part of the exit can force a turn at its corner.
    /// Endpoint order is local to each portal, independent of cell winding.
    fn project(self, root: Point2, exit: Self) -> (Option<Self>, [bool; 2]) {
        let area = orientation(root, self.a, self.b);
        if area == 0.0 {
            return if self.covers(Self { a: root, b: root }) {
                (Some(exit), [false; 2])
            } else {
                (None, [true; 2])
            };
        }
        let sign = area.signum();
        let mut lo = 0.0_f64;
        let mut hi = 1.0_f64;
        let mut clip = |a, b| {
            let u = orientation(a, b, exit.a) * sign;
            let v = orientation(a, b, exit.b) * sign;
            if u < 0.0 && v < 0.0 {
                hi = 0.0;
            } else if u < 0.0 {
                lo = lo.max(u / (u - v));
            } else if v < 0.0 {
                hi = hi.min(u / (u - v));
            } else {
                return false;
            }
            true
        };
        let mut turns = [clip(root, self.a), clip(self.b, root)];
        // Overlapping cells can put an exit behind the entry line.
        if clip(self.b, self.a) {
            turns = [true; 2];
        }
        if lo >= hi {
            return (None, turns);
        }
        let visible = Self {
            a: if lo == 0.0 {
                exit.a
            } else {
                interpolate_segment(exit.a, exit.b, lo)
            },
            b: if hi == 1.0 {
                exit.b
            } else {
                interpolate_segment(exit.a, exit.b, hi)
            },
        };
        (Some(visible), turns)
    }

    /// Estimates distance through this interval, ignoring later portals.
    /// Reflect the goal when it and the root lie on the same side. If the
    /// resulting line misses the interval, compare detours via its endpoints.
    /// The reconstructed route still needs a walkability check.
    fn to_goal(self, root: Point2, goal: Point2) -> (f64, Option<Point2>) {
        let side = orientation(self.a, self.b, goal);
        let reflected = orientation(self.a, self.b, root) * side > 0.0;
        let target = if reflected {
            let dx = self.b.x - self.a.x;
            let dy = self.b.y - self.a.y;
            let scale = 2.0 * side / (dx * dx + dy * dy);
            Point2::new(goal.x + dy * scale, goal.y - dx * scale)
        } else {
            goal
        };
        let u = orientation(root, target, self.a);
        let v = orientation(root, target, self.b);
        if u == 0.0
            && v == 0.0
            && (point_on_segment(root, self.a, self.b)
                || point_on_segment(goal, self.a, self.b)
                || point_on_segment(self.a, root, goal))
        {
            return (root.distance_to(goal), None);
        }
        if u * v <= 0.0 && u != v {
            let turn = reflected.then(|| interpolate_segment(self.a, self.b, u / (u - v)));
            return (root.distance_to(target), turn);
        }
        let via = |p| root.distance_to(p) + goal.distance_to(p);
        let a = via(self.a);
        let b = via(self.b);
        if a <= b {
            (a, Some(self.a))
        } else {
            (b, Some(self.b))
        }
    }
}
