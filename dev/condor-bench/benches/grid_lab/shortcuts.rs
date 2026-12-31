//! Waypoint shortcutting versus exhaustive ordered deletion on 3×3 grids.
//! Each iteration solves every supplied snapshot and reads the cost, kept
//! indices and points. `edit-undo` uses three prebuilt snapshots; no grid
//! mutation is timed. The two methods must agree before timing.

use std::hint::black_box;

use condor::{AnyAnglePath, Cell, Grid, Point, Point2, ShortcutError, shortcut_waypoints};
use criterion::Criterion;

// These 3×3 boards have at most one obstacle, so no pinches. With integer
// endpoints every grid crossing is at a multiple of 1/6. Test the interior
// of each interval in twelfths, leaving boundary travel and tangencies legal.
fn visible(grid: &Grid, a: Point2, b: Point2) -> bool {
    grid.is_walkable(Point::new(1, 1))
        || (1..12).step_by(2).all(|t| {
            let outside = |x, y| {
                let p = x * f64::from(12 - t) + y * f64::from(t);
                p <= 12.0 || p >= 24.0
            };
            outside(a.x, b.x) || outside(a.y, b.y)
        })
}

// The reference compares floating-point lengths directly, then breaks ties
// by waypoint count and original index sequence, including repeated stops.
fn deletions(grid: &Grid, route: &[Point2]) -> (Vec<usize>, AnyAnglePath) {
    let end = route.len() - 1;
    let (kept, _) = (0..1usize << (end - 1))
        .filter_map(|mask| {
            let kept: Vec<_> = (0..=end)
                .filter(|&i| i == 0 || i == end || mask & (1 << (i - 1)) != 0)
                .collect();
            let mut length = 0.0;
            for ij in kept.windows(2) {
                let (a, b) = (route[ij[0]], route[ij[1]]);
                if !visible(grid, a, b) {
                    return None;
                }
                length += a.distance_to(b);
            }
            Some((kept, length))
        })
        .min_by(|(a, x), (b, y)| x.total_cmp(y).then_with(|| (a.len(), a).cmp(&(b.len(), b))))
        .unwrap();
    let path = AnyAnglePath::from_points(kept.iter().map(|&i| route[i]).collect()).unwrap();
    (kept, path)
}

fn play(kept: &[usize], path: &AnyAnglePath) {
    black_box(path.cost());
    for (&index, &point) in kept.iter().zip(path.points()) {
        black_box((index, point));
    }
}

fn compare(
    c: &mut Criterion,
    case: &str,
    grids: &[&Grid],
    route: &[Point2],
    expected: &[&[usize]],
) {
    assert_eq!(grids.len(), expected.len());
    for (&grid, &indices) in grids.iter().zip(expected) {
        assert!(route.windows(2).all(|p| visible(grid, p[0], p[1])));
        let (kept, path) = deletions(grid, route);
        assert_eq!(kept, indices);
        let answer = shortcut_waypoints(grid, route).unwrap();
        assert_eq!(answer.kept_indices(), kept);
        assert_eq!(answer.path(), &path);
    }
    c.bench_function(&format!("shortcut-waypoints/{case}/shortcut"), |b| {
        b.iter(|| {
            for &grid in black_box(grids) {
                let answer = shortcut_waypoints(grid, black_box(route)).unwrap();
                play(answer.kept_indices(), answer.path());
            }
        })
    });
    c.bench_function(&format!("shortcut-waypoints/{case}/deletions"), |b| {
        b.iter(|| {
            for &grid in black_box(grids) {
                let (kept, path) = deletions(grid, black_box(route));
                play(&kept, &path);
            }
        })
    });
}

pub(super) fn run(c: &mut Criterion) {
    let blocked = condor::grid!["...", ".#.", "..."].unwrap();
    let mut open = blocked.clone();
    open.set_cell(Point::new(1, 1), Cell::Open).unwrap();
    let route = [(0, 0), (1, 0), (2, 0), (2, 1), (3, 1), (3, 2), (3, 3)]
        .map(|(x, y)| Point2::new(x.into(), y.into()));
    let [start, first, second, bend, farthest, last, goal] = route;

    // The route via the farthest visible stop is longer than the one via stop 3.
    let far = (1..route.len())
        .rfind(|&i| visible(&blocked, start, route[i]))
        .unwrap();
    assert_eq!(far, 4);
    assert!(visible(&blocked, route[far], goal));
    let via = |p: Point2| start.distance_to(p) + p.distance_to(goal);
    assert!(via(route[far]) > via(bend));

    // Closing the center invalidates a skipped leg even though the shortcut
    // stays clear. This validation error is checked outside the timed cases.
    let invalidated = [start, first, goal, second];
    assert_eq!(
        shortcut_waypoints(&open, &invalidated)
            .unwrap()
            .kept_indices(),
        [0, 3]
    );
    assert_eq!(
        shortcut_waypoints(&blocked, &invalidated),
        Err(ShortcutError::InvalidLeg(1))
    );

    compare(c, "direct", &[&open], &route, &[&[0, 6]]);
    compare(c, "obstructed", &[&blocked], &route, &[&[0, 3, 6]]);
    compare(
        c,
        "reverse",
        &[&blocked],
        &[goal, last, farthest, bend, start],
        &[&[0, 3, 4]],
    );
    compare(
        c,
        "repeat",
        &[&blocked],
        &[start, bend, bend, farthest, goal],
        &[&[0, 1, 4]],
    );
    compare(
        c,
        "unchanged",
        &[&blocked],
        &[start, bend, goal],
        &[&[0, 1, 2]],
    );
    compare(
        c,
        "edit-undo",
        &[&blocked, &open, &blocked],
        &route,
        &[&[0, 3, 6], &[0, 6], &[0, 3, 6]],
    );
}
