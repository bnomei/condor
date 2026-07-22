#![allow(dead_code)]

use condor::{
    AnyAngleSearchRequest, Grid, PreparedAnyAngleGrid, PreparedAnyAngleGridBuilder,
    any_angle::exact_oracle_v0::{
        AnyAngleSamplingReferenceOracle, AnyAngleVisibilityGraphOracle, approximately_equal,
        sampling_segment_is_legal, segment_is_legal,
    },
};

pub fn preprocess_grid(grid: &Grid) -> PreparedAnyAngleGrid {
    PreparedAnyAngleGridBuilder::new()
        .preprocess(grid)
        .expect("preprocess should succeed")
}

pub fn assert_prepared_matches_oracle(grid: &Grid, request: AnyAngleSearchRequest, label: &str) {
    let prepared = preprocess_grid(grid);
    assert_prepared_matches_oracle_with(&prepared, grid, request, label);
}

pub fn assert_prepared_matches_oracle_with(
    prepared: &PreparedAnyAngleGrid,
    grid: &Grid,
    request: AnyAngleSearchRequest,
    label: &str,
) {
    let oracle = AnyAngleVisibilityGraphOracle
        .search(grid, request)
        .expect("oracle request should be valid");
    let prepared_result = prepared
        .search(request)
        .expect("prepared request should be valid");

    assert_eq!(
        prepared_result.is_found(),
        oracle.is_found(),
        "reachability mismatch for {label}"
    );
    if !oracle.is_found() {
        return;
    }

    let oracle_cost = oracle.path().expect("oracle path").cost();
    let path = prepared_result.path().expect("prepared path");
    assert_eq!(path.points().first(), Some(&request.start), "{label} start");
    assert_eq!(path.points().last(), Some(&request.goal), "{label} goal");
    assert_prepared_path_segments_valid(grid, path.points(), label);
    assert!(
        approximately_equal(path.cost(), oracle_cost),
        "cost mismatch on {label}: prepared {}, oracle {oracle_cost}",
        path.cost()
    );
}

pub fn assert_prepared_matches_sampling_oracle_with(
    prepared: &PreparedAnyAngleGrid,
    grid: &Grid,
    request: AnyAngleSearchRequest,
    label: &str,
) {
    let reference = AnyAngleSamplingReferenceOracle
        .search(grid, request)
        .expect("sampling oracle request should be valid");
    let prepared_result = prepared
        .search(request)
        .expect("prepared request should be valid");

    assert_eq!(
        prepared_result.is_found(),
        reference.is_found(),
        "sampling reachability mismatch for {label}"
    );
    if !reference.is_found() {
        return;
    }

    let reference_cost = reference.path().expect("sampling oracle path").cost();
    let path = prepared_result.path().expect("prepared path");
    assert_eq!(path.points().first(), Some(&request.start), "{label} start");
    assert_eq!(path.points().last(), Some(&request.goal), "{label} goal");
    assert_prepared_path_segments_valid(grid, path.points(), label);
    assert!(
        approximately_equal(path.cost(), reference_cost),
        "sampling cost mismatch on {label}: prepared {}, reference {reference_cost}",
        path.cost()
    );
}

fn assert_prepared_path_segments_valid(
    grid: &Grid,
    points: &[condor::polygonal::Point2],
    label: &str,
) {
    for pair in points.windows(2) {
        assert!(
            segment_is_legal(grid, pair[0], pair[1]),
            "illegal kernel segment on {label}"
        );
        assert!(
            sampling_segment_is_legal(grid, pair[0], pair[1]),
            "illegal sampling segment on {label}"
        );
    }
}
