//! Theta* agreement on open grids and waypoint shortcut legality, ties and validation.

use condor_grid::{
    AnyAnglePathfinder, AnyAngleSearchRequest, Cell, Grid, LazyThetaStar, Point, Point2,
    ShortcutError, ThetaStar, has_line_of_sight, shortcut_waypoints,
};

#[test]
fn mature_any_angle_solvers_agree_on_an_open_grid() {
    let grid = Grid::new(3, 3).expect("small grid is valid");
    let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0));

    let theta = ThetaStar
        .search(&grid, request)
        .expect("valid open request");
    let lazy = LazyThetaStar
        .search(&grid, request)
        .expect("valid open request");

    assert!(theta.is_found() && lazy.is_found());
    assert!(
        (theta.path().expect("theta path").cost() - lazy.path().expect("lazy path").cost()).abs()
            < 1e-9
    );
}

#[test]
fn shortcut_beats_the_farthest_visible_stop_and_tracks_edits() {
    let mut grid = Grid::new(3, 3).unwrap();
    let stops = [(0, 0), (1, 0), (2, 0), (2, 1), (3, 1), (3, 2), (3, 3)]
        .map(|(x, y)| Point2::new(x.into(), y.into()));
    for cell in [Cell::Blocked, Cell::Open, Cell::Blocked] {
        grid.set_cell(Point::new(1, 1), cell).unwrap();
        let result = shortcut_waypoints(&grid, &stops).unwrap();
        if cell == Cell::Blocked {
            assert!(has_line_of_sight(&grid, stops[0], stops[4]));
            assert!(!has_line_of_sight(&grid, stops[0], stops[5]));
            assert_eq!(result.kept_indices(), [0, 3, 6]);
            assert_eq!(result.path().points(), [stops[0], stops[3], stops[6]]);
            assert_eq!(result.path().cost(), 2.0 * 5_f64.sqrt());
        } else {
            assert_eq!(result.kept_indices(), [0, 6]);
        }
    }
}

#[test]
fn shortcut_resolves_ties_in_travel_order_after_minimizing_legs() {
    let mut grid = Grid::new(6, 6).unwrap();
    grid.set_cell(Point::new(2, 2), Cell::Blocked).unwrap();
    let mut stops = [(0, 0), (1, 2), (2, 4), (2, 2), (4, 2), (4, 2), (6, 6)]
        .map(|(x, y)| Point2::new(x.into(), y.into()));
    // Splitting the leg at index 1 preserves length but adds a leg.
    // In reverse, both occurrences of (4, 2) precede (2, 4).
    for via in [2, 1] {
        let result = shortcut_waypoints(&grid, &stops).unwrap();
        assert_eq!(result.kept_indices(), [0, via, 6]);
        assert_eq!(result.path().points(), [stops[0], stops[via], stops[6]]);
        stops.reverse();
    }
}

#[test]
fn shortcut_preserves_pinches_and_rejects_an_invalid_detour_before_deletion() {
    let mut grid = condor_grid::grid![".#", "#."].unwrap();
    let [a, b, c] = [0.0, 1.0, 2.0].map(|v| Point2::new(v, v));
    assert_eq!(
        shortcut_waypoints(&grid, &[a, b, c])
            .unwrap()
            .kept_indices(),
        [0, 1, 2]
    );
    assert_eq!(
        shortcut_waypoints(&grid, &[a, c]),
        Err(ShortcutError::InvalidLeg(0))
    );
    let loop_trip = [a, b, b, c, b, a];
    let trip = shortcut_waypoints(&grid, &loop_trip).unwrap();
    assert_eq!(trip.kept_indices(), [0, 5]);
    assert_eq!(trip.path().points(), [a, a]);
    grid.set_cell(Point::new(1, 1), Cell::Blocked).unwrap();
    assert_eq!(
        shortcut_waypoints(&grid, &loop_trip),
        Err(ShortcutError::InvalidLeg(2))
    );
    grid.set_cell(Point::new(0, 0), Cell::Blocked).unwrap();
    let seam = [Point2::new(0.0, 1.0), b, Point2::new(2.0, 1.0)];
    assert_eq!(
        shortcut_waypoints(&grid, &seam).unwrap().kept_indices(),
        [0, 2]
    );
}

#[test]
fn shortcut_snaps_singletons_and_checks_even_skippable_vertices() {
    let grid = Grid::new(3, 2).unwrap();
    let corner = Point2::new(3.0 + 5e-10, -0.0);
    let one = shortcut_waypoints(&grid, &[corner]).unwrap();
    assert_eq!(one.kept_indices(), [0]);
    assert_eq!(one.path().points(), [Point2::new(3.0, 0.0)]);
    for x in [f64::NAN, f64::INFINITY, -1e-12, 0.2, 3.0 + 2e-9, 4.0] {
        let stops = [corner, Point2::new(x, 0.0), corner];
        assert_eq!(
            shortcut_waypoints(&grid, &stops),
            Err(ShortcutError::InvalidWaypoint(1))
        );
    }
}
