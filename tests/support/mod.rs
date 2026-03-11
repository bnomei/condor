use condor::{Grid, Path, Point, SearchResult};

pub fn expect_found_path<'a>(result: &'a SearchResult, algorithm: &str, fixture: &str) -> &'a Path {
    assert!(
        result.is_found(),
        "{algorithm} should find the {fixture} fixture"
    );

    result
        .path
        .as_ref()
        .unwrap_or_else(|| panic!("{algorithm} should return a path for the {fixture} fixture"))
}

pub fn assert_exact_path_cost(
    result: &SearchResult,
    expected_cost: usize,
    algorithm: &str,
    fixture: &str,
) {
    assert_eq!(
        result.stats.path_cost,
        Some(expected_cost),
        "{algorithm} should preserve exact cost for the {fixture} fixture"
    );
}

pub fn assert_no_path(result: &SearchResult, algorithm: &str, fixture: &str) {
    assert!(
        !result.is_found(),
        "{algorithm} should report no path for the {fixture} fixture"
    );
    assert!(
        result.path.is_none(),
        "{algorithm} should not return a bogus path for the {fixture} fixture"
    );
    assert_eq!(
        result.stats.path_cost, None,
        "{algorithm} should not report a path cost for the {fixture} fixture"
    );
}

pub fn assert_path_valid(
    grid: &Grid,
    path: &[Point],
    start: Point,
    goal: Point,
    algorithm: &str,
    fixture: &str,
) {
    assert_eq!(
        path.first(),
        Some(&start),
        "{algorithm} path for the {fixture} fixture should start at the request start"
    );
    assert_eq!(
        path.last(),
        Some(&goal),
        "{algorithm} path for the {fixture} fixture should end at the request goal"
    );

    for step in path {
        assert!(
            grid.contains(*step),
            "{algorithm} returned an out-of-bounds step for the {fixture} fixture"
        );
        assert!(
            grid.is_walkable(*step),
            "{algorithm} returned a blocked step for the {fixture} fixture"
        );
    }

    for pair in path.windows(2) {
        let dx = pair[0].x.abs_diff(pair[1].x);
        let dy = pair[0].y.abs_diff(pair[1].y);
        assert_eq!(
            dx + dy,
            1,
            "{algorithm} path for the {fixture} fixture must move one cardinal cell"
        );
    }
}
