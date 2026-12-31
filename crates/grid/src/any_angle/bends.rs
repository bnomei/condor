//! Shortest visible subsequence of an ordered waypoint route on one grid snapshot.
//!
//! Each input index stores the best suffix starting there. Integer bounds
//! compare Euclidean lengths before the final path cost is rounded to `f64`.

use super::geometry::{
    canonicalize_grid_vertex, sampling_vertex_segment_is_legal, vertex_segment_is_legal,
};
use crate::{AnyAnglePath, Grid, Point, Point2};
use std::cmp::Ordering;

const MAX_STOPS: usize = 4096;

/// Why [`shortcut_waypoints`] could not return a route. Indices are zero-based.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum ShortcutError {
    /// A route needs at least one waypoint.
    #[error("empty waypoint route")]
    Empty,
    /// The first waypoint that does not snap to an in-bounds grid vertex.
    #[error("waypoint {0} is not a valid grid vertex")]
    InvalidWaypoint(usize),
    /// The first illegal original leg, identified by its starting index.
    #[error("illegal leg starting at waypoint {0}")]
    InvalidLeg(usize),
    /// Either side exceeds 262,143 cells or the area exceeds `i32::MAX` cells.
    #[error("grid exceeds the waypoint shortcut limits")]
    GridLimit,
    /// The valid route has more than 4,096 waypoints, counting repeats.
    #[error("route exceeds the {MAX_STOPS} waypoint limit")]
    WaypointLimit,
    /// Unable to distinguish two lengths or prove them equal.
    #[error("cannot determine the shorter waypoint route")]
    Indeterminate,
    /// Storage for the calculation or result was refused.
    #[error("cannot allocate waypoint shortcut storage")]
    AllocationFailed,
    /// The route failed an internal consistency check.
    #[error("could not verify the waypoint shortcut")]
    VerificationFailed,
}

/// The retained waypoint occurrences and their validated path on the queried grid.
#[derive(Debug, PartialEq)]
pub struct WaypointShortcut {
    kept: Vec<usize>,
    path: AnyAnglePath,
}

impl WaypointShortcut {
    /// Strictly increasing, zero-based input indices, including both ends.
    #[must_use]
    pub fn kept_indices(&self) -> &[usize] {
        &self.kept
    }

    /// Snapped vertices in the same order as [`Self::kept_indices`].
    #[must_use]
    pub fn path(&self) -> &AnyAnglePath {
        &self.path
    }
}

fn storage<T>(capacity: usize) -> Result<Vec<T>, ShortcutError> {
    let mut items = Vec::new();
    items
        .try_reserve_exact(capacity)
        .map_err(|_| ShortcutError::AllocationFailed)?;
    Ok(items)
}

// Canonical, inclusive lattice vertices. Keep equal coordinates at distinct
// indices: even coincident first and last occurrences belong to the contract.
fn validate(grid: &Grid, input: &[Point2]) -> Result<Vec<Point2>, ShortcutError> {
    if input.is_empty() {
        return Err(ShortcutError::Empty);
    }
    if grid.cell_count() > i32::MAX as usize || grid.width().max(grid.height()) >= 1 << 18 {
        return Err(ShortcutError::GridLimit);
    }
    // Validate even over-limit routes without allocating proportional storage.
    let oversized = input.len() > MAX_STOPS;
    let mut points = storage(if oversized { 0 } else { input.len() })?;
    let mut penultimate = None;
    let mut previous = None;
    let mut bad_leg = None;
    let (width, height) = (grid.width() as f64, grid.height() as f64);
    for (i, &point) in input.iter().enumerate() {
        let v = canonicalize_grid_vertex(point)
            .filter(|v| v.x <= width && v.y <= height)
            .ok_or(ShortcutError::InvalidWaypoint(i))?;
        // Canonical coordinates are nonnegative. Normalize signed zero.
        let vertex = Point2::new(v.x.abs(), v.y.abs());
        // The reverse of the preceding legal leg is legal on this snapshot.
        if !grid.is_all_open()
            && bad_leg.is_none()
            && penultimate != Some(vertex)
            && previous.is_some_and(|a| !vertex_segment_is_legal(grid, a, vertex))
        {
            bad_leg = Some(i - 1);
        }
        penultimate = previous;
        previous = Some(vertex);
        if !oversized {
            points.push(vertex);
        }
    }
    if let Some(i) = bad_leg {
        return Err(ShortcutError::InvalidLeg(i));
    }
    if oversized {
        return Err(ShortcutError::WaypointLimit);
    }
    Ok(points)
}

// Delta < 2^18 on each axis, so q < 2^37. The two scaled squares
// q·2^24 and q·2^88 fit u64 and u128, respectively. At most 4095 legs
// per route put their scaled sums below 2^43 and 2^75 respectively.
fn square(a: Point2, b: Point2) -> u64 {
    // All intermediates are integers exactly representable in f64.
    let (dx, dy) = (a.x - b.x, a.y - b.y);
    (dx * dx + dy * dy) as u64
}

#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
struct Bounds {
    lo: u64,
    hi: u64,
}

impl Bounds {
    fn with_leg(self, q: u64) -> Self {
        let scaled = q << 24;
        let floor = scaled.isqrt();
        Self {
            lo: self.lo + floor,
            hi: self.hi + floor + u64::from(floor * floor != scaled),
        }
    }
}

// Verify the chosen legs with the DDA traversal rather than the row scan
// used for selection. Their length bounds must match the winning suffix.
fn emit(
    grid: &Grid,
    points: &[Point2],
    kept: Vec<usize>,
    expected: Bounds,
) -> Result<WaypointShortcut, ShortcutError> {
    if kept.first() != Some(&0)
        || kept.last() != Some(&(points.len() - 1))
        || kept.windows(2).any(|ij| ij[0] >= ij[1])
    {
        return Err(ShortcutError::VerificationFailed);
    }
    let mut bounds = Bounds::default();
    let mut path = storage(kept.len())?;
    path.extend(kept.iter().map(|&i| points[i]));
    for pair in path.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        if !sampling_vertex_segment_is_legal(grid, a, b) {
            return Err(ShortcutError::VerificationFailed);
        }
        bounds = bounds.with_leg(square(a, b));
    }
    if bounds != expected {
        return Err(ShortcutError::VerificationFailed);
    }
    let path = AnyAnglePath::from_points(path).map_err(|_| ShortcutError::VerificationFailed)?;
    Ok(WaypointShortcut { kept, path })
}

#[derive(Clone, Copy, Default)]
struct Label {
    cost: Bounds,
    legs: usize,
    next: usize,
}

impl Label {
    fn extend(labels: &[Self], j: usize, q: u64) -> Self {
        Self {
            cost: labels[j].cost.with_leg(q),
            legs: labels[j].legs + 1,
            next: j,
        }
    }
}

// Walk the two proposed chains only up to their first common stop. Advancing
// the smaller index cannot skip that stop, even when coordinates repeat.
fn difference(
    points: &[Point2],
    labels: &[Label],
    i: usize,
    mut a: usize,
    mut b: usize,
) -> impl Iterator<Item = (u64, i64)> {
    let leg = move |u: usize, v: usize| square(points[u], points[v]);
    [(leg(i, a), 1), (leg(i, b), -1)]
        .into_iter()
        .chain(std::iter::from_fn(move || {
            let (at, sign) = match a.cmp(&b) {
                Ordering::Less => (&mut a, 1),
                Ordering::Greater => (&mut b, -1),
                Ordering::Equal => return None,
            };
            let next = labels[*at].next;
            let q = leg(*at, next);
            *at = next;
            Some((q, sign))
        }))
}

fn reserve_delta(delta: &mut Vec<(u64, i64)>, legs: usize) -> Result<(), ShortcutError> {
    delta.clear();
    delta
        .try_reserve(legs)
        .map_err(|_| ShortcutError::AllocationFailed)
}

fn compare(
    points: &[Point2],
    labels: &[Label],
    i: usize,
    a: Label,
    b: Label,
    delta: &mut Vec<(u64, i64)>,
) -> Result<Ordering, ShortcutError> {
    if a.cost.hi < b.cost.lo {
        return Ok(Ordering::Less);
    }
    if a.cost.lo > b.cost.hi {
        return Ok(Ordering::Greater);
    }
    if a.cost.lo != a.cost.hi || b.cost.lo != b.cost.hi {
        let (mut low, mut high) = (0i128, 0i128);
        for (q, sign) in difference(points, labels, i, a.next, b.next) {
            let scaled = u128::from(q) << 88;
            let floor = scaled.isqrt();
            let unit = i128::from(floor * floor != scaled);
            if sign > 0 {
                low += floor as i128;
                high += floor as i128 + unit;
            } else {
                low -= floor as i128 + unit;
                high -= floor as i128;
            }
        }
        if high < 0 {
            return Ok(Ordering::Less);
        }
        if low > 0 {
            return Ok(Ordering::Greater);
        }
        // Matching coefficients of each square-free radical prove equality.
        // A mismatch alone cannot order the lengths when the bounds overlap.
        reserve_delta(delta, a.legs + b.legs)?;
        for (mut q, mut count) in difference(points, labels, i, a.next, b.next) {
            if q == 0 {
                continue;
            }
            let mut d = 2;
            while d * d <= q {
                if q.is_multiple_of(d * d) {
                    q /= d * d;
                    count *= d as i64;
                } else {
                    d += 1;
                }
            }
            delta.push((q, count));
        }
        delta.sort_unstable_by_key(|&(q, _)| q);
        for group in delta.chunk_by(|a, b| a.0 == b.0) {
            if group.iter().map(|&(_, count)| count).sum::<i64>() != 0 {
                return Err(ShortcutError::Indeterminate);
            }
        }
    }
    Ok((a.legs, a.next).cmp(&(b.legs, b.next)))
}

/// Removes optional stops from an ordered route without moving or adding vertices.
///
/// All original legs must be legal on this grid, even those skipped in the result.
/// Coordinates must be finite, nonnegative and within `1e-9` of an integer. The
/// snapped vertices may lie on the outer boundary. Legs may follow grid lines,
/// but may not enter blocked cells or cross a diagonal pinch on a slope.
///
/// Keeps the first and last occurrences even if coincident (a singleton stays
/// a singleton). Minimizes Euclidean length, then leg count, then the sequence
/// of original indices in lexicographic order. The rounded [`AnyAnglePath::cost`]
/// does not decide ties. The search can check quadratically many pairs and
/// uses linear storage. Revalidate the route after editing the grid.
///
/// # Errors
///
/// [`ShortcutError`] distinguishes empty input, unsupported grid, invalid
/// waypoint, illegal leg and excessive waypoint count, in that priority order.
/// `WaypointLimit`, `Indeterminate` and `VerificationFailed` occur only after
/// the original route has passed validation on this grid. `AllocationFailed`
/// can interrupt validation. No error returns a substitute route.
pub fn shortcut_waypoints(
    grid: &Grid,
    input: &[Point2],
) -> Result<WaypointShortcut, ShortcutError> {
    let p = validate(grid, input)?;
    let end = p.len() - 1;
    if end <= 1 || grid.is_all_open() || vertex_segment_is_legal(grid, p[0], p[end]) {
        let mut kept = storage(2)?;
        kept.push(0);
        if end != 0 {
            kept.push(end);
        }
        return emit(
            grid,
            &p,
            kept,
            Bounds::default().with_leg(square(p[0], p[end])),
        );
    }

    let mut labels = storage(p.len())?;
    labels.resize(p.len(), Label::default());
    let mut covered = storage(p.len())?;
    covered.resize(p.len(), false);
    let mut delta = Vec::new();
    // The last original leg was validated. Keep the goal even if coincident.
    labels[end - 1] = Label::extend(&labels, end, square(p[end - 1], p[end]));
    let (mut lo, mut hi) = (p[end], p[end]);
    for i in (0..end - 1).rev() {
        let a = p[i];
        let v = p[i + 2];
        lo = Point2::new(lo.x.min(v.x), lo.y.min(v.y));
        hi = Point2::new(hi.x.max(v.x), hi.y.max(v.y));
        // Same later choices as the next row. Keeping both occurrences
        // would only add a zero-length leg.
        if a == p[i + 1] {
            labels[i] = labels[i + 1];
            continue;
        }
        // If all stops beyond i+1 lie strictly in one quadrant, every
        // shortcut must enter the same incident cell. Strict comparisons
        // leave travel along grid lines to the search.
        if (a.x < lo.x || a.x > hi.x)
            && (a.y < lo.y || a.y > hi.y)
            && !grid.is_walkable(Point::new(
                a.x as usize - usize::from(a.x > hi.x),
                a.y as usize - usize::from(a.y > hi.y),
            ))
        {
            labels[i] = Label::extend(&labels, i + 1, square(a, p[i + 1]));
            continue;
        }
        // A legal direct leg wins even on a collinear tie. The first row's
        // endpoint probe already failed. Consecutive legs were validated.
        if i != 0 && vertex_segment_is_legal(grid, a, p[end]) {
            labels[i] = Label::extend(&labels, end, square(a, p[end]));
            continue;
        }
        let mut best: Option<Label> = None;
        for j in (i + 1..end).rev() {
            // In this row covered[k] means some feasible option is no
            // longer than the chord to k (even if illegal) plus k's suffix.
            // Extending that bound via j is safe by triangle inequality;
            // if lengths tie, removing j strictly improves the leg count.
            // Every referenced flag except the permanent false goal has
            // already been overwritten in this row.
            covered[j] = true;
            if covered[labels[j].next] {
                continue;
            }
            let q = square(a, p[j]);
            if let Some(old) = &mut best {
                let rest = labels[j].cost.lo;
                if rest > old.cost.hi || u128::from(old.cost.hi - rest).pow(2) < u128::from(q) << 24
                {
                    continue;
                }
                // Same bend and same successor prove identical rays and suffix.
                // Keep the earlier occurrence, including the fallible scratch
                // reservation that comparing these tied chains would make.
                if p[j] == p[old.next] && labels[j].next == labels[old.next].next {
                    if old.cost.lo != old.cost.hi {
                        reserve_delta(&mut delta, 2 * old.legs)?;
                    }
                    old.next = j;
                    continue;
                }
            }
            if j != i + 1 && !vertex_segment_is_legal(grid, a, p[j]) {
                covered[j] = false;
                continue;
            }
            let candidate = Label::extend(&labels, j, q);
            if let Some(old) = best
                && compare(&p, &labels, i, candidate, old, &mut delta)? != Ordering::Less
            {
                continue;
            }
            best = Some(candidate);
        }
        labels[i] = best.ok_or(ShortcutError::VerificationFailed)?;
    }
    let mut kept = storage(labels[0].legs + 1)?;
    let mut i = 0;
    kept.push(i);
    while i != end {
        i = labels[i].next;
        kept.push(i);
    }
    if kept.len() != labels[0].legs + 1 {
        return Err(ShortcutError::VerificationFailed);
    }
    emit(grid, &p, kept, labels[0].cost)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cell;

    #[test]
    fn repeated_bends_can_have_different_onward_routes() {
        let grid = crate::grid!["###", "###", "###", "###"].unwrap();
        let stops = [
            (0, 0),
            (0, 1),
            (1, 1),
            (1, 0),
            (1, 2),
            (1, 0),
            (1, 4),
            (3, 4),
            (3, 2),
        ]
        .map(|(x, y)| Point2::new(x.into(), y.into()));
        // Both visits to (1, 0) are visible along the boundary despite the
        // blocked corner. Only the first can take the shorter turn at (1, 2).
        let route = shortcut_waypoints(&grid, &stops).unwrap();
        assert_eq!(route.kept_indices(), [0, 3, 4, 8]);
        assert_eq!(route.path().cost(), 5.0);
    }

    #[test]
    fn competing_landings_require_more_than_a_display_cost() {
        for m in [16_000, 60_000] {
            let mut grid = Grid::new(2 * m + 1, 2).unwrap();
            grid.set_cell(Point::new(m, 0), Cell::Blocked).unwrap();
            let mut stops = [(0, 0), (m - 1, 1), (m, 1), (2 * m + 1, 2)]
                .map(|(x, y)| Point2::new(x as f64, y as f64));
            // Strict convexity favors the landing nearer the midpoint, even
            // when the two sums round alike. The wider map defeats refinement.
            for via in [2, 1] {
                let result = shortcut_waypoints(&grid, &stops);
                if m == 16_000 {
                    assert_eq!(result.unwrap().kept_indices(), [0, via, 3]);
                } else {
                    assert_eq!(result, Err(ShortcutError::Indeterminate));
                }
                stops.reverse();
            }
            grid.set_cell(Point::new(m, 0), Cell::Open).unwrap();
            assert_eq!(
                shortcut_waypoints(&grid, &stops).unwrap().kept_indices(),
                [0, 3]
            );
        }
    }

    #[test]
    fn validate_the_tail_even_above_the_waypoint_limit() {
        let mut grid = Grid::new(262_143, 1).unwrap();
        let mut stops = vec![Point2::new(0.0, 0.0); 4096];
        stops[4095] = Point2::new(262_143.0, 0.0);
        assert_eq!(
            shortcut_waypoints(&grid, &stops).unwrap().kept_indices(),
            [0, 4095]
        );
        stops.push(Point2::new(262_142.0, 1.0));
        assert_eq!(
            shortcut_waypoints(&grid, &stops),
            Err(ShortcutError::WaypointLimit)
        );
        grid.set_cell(Point::new(262_142, 0), Cell::Blocked)
            .unwrap();
        assert_eq!(
            shortcut_waypoints(&grid, &stops),
            Err(ShortcutError::InvalidLeg(4095))
        );
        stops.push(Point2::new(262_144.0, 1.0));
        assert_eq!(
            shortcut_waypoints(&grid, &stops),
            Err(ShortcutError::InvalidWaypoint(4097))
        );
        let wide = Grid::new(262_144, 1).unwrap();
        assert_eq!(
            shortcut_waypoints(&wide, &stops),
            Err(ShortcutError::GridLimit)
        );
        assert_eq!(shortcut_waypoints(&wide, &[]), Err(ShortcutError::Empty));
    }
}
