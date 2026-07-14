use condor::{
    Grid, Navmesh, NavmeshPath, NavmeshQuery, NavmeshSearchStats, NoPathProof, Path, Point, Point2,
    PolygonPath, PolygonScene, PolygonSearchRequest, PolygonSearchStats, SearchOutcome,
    SearchStats, SeparationAxis,
};

type GridOutcome = SearchOutcome<Path, SearchStats>;
type PolygonOutcome = SearchOutcome<PolygonPath, PolygonSearchStats>;
type NavmeshOutcome = SearchOutcome<NavmeshPath, NavmeshSearchStats>;

pub mod anya_oracle_parity;
pub mod navmesh_exact_oracle;
pub mod prepared_oracle_parity;
pub mod story_gate;

const POLYGON_EPSILON: f64 = 1e-9;

#[allow(dead_code)]
pub fn expect_found_path<'a>(outcome: &'a GridOutcome, algorithm: &str, fixture: &str) -> &'a Path {
    assert!(
        outcome.is_found(),
        "{algorithm} should find the {fixture} fixture"
    );

    outcome
        .path()
        .unwrap_or_else(|| panic!("{algorithm} should return a path for the {fixture} fixture"))
}

#[allow(dead_code)]
pub fn assert_exact_path_cost(
    result: &GridOutcome,
    expected_cost: usize,
    algorithm: &str,
    fixture: &str,
) {
    assert_eq!(
        result.cost(),
        Some(expected_cost),
        "{algorithm} should preserve exact cost for the {fixture} fixture"
    );
}

#[allow(dead_code)]
pub fn assert_no_path(outcome: &GridOutcome, algorithm: &str, fixture: &str) {
    assert!(
        !outcome.is_found(),
        "{algorithm} should report no path for the {fixture} fixture"
    );
    assert!(
        outcome.path().is_none(),
        "{algorithm} should not return a bogus path for the {fixture} fixture"
    );
    assert_eq!(
        outcome.cost(),
        None,
        "{algorithm} should not report a path cost for the {fixture} fixture"
    );
}

#[allow(dead_code)]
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

#[allow(dead_code)]
pub fn assert_polygon_scene_valid(
    scene: &PolygonScene,
    request: PolygonSearchRequest,
    fixture: &str,
) {
    scene.validate(request).unwrap_or_else(|error| {
        panic!("polygon scene for the {fixture} fixture should validate: {error}")
    });
}

#[allow(dead_code)]
pub fn assert_polygon_exact_path_cost(
    scene: &PolygonScene,
    request: PolygonSearchRequest,
    expected_cost: f64,
    witness_path: &[Point2],
    fixture: &str,
) {
    assert_polygon_scene_valid(scene, request, fixture);
    assert_eq!(
        witness_path.first(),
        Some(&request.start),
        "polygon witness path for the {fixture} fixture should start at the request start"
    );
    assert_eq!(
        witness_path.last(),
        Some(&request.goal),
        "polygon witness path for the {fixture} fixture should end at the request goal"
    );

    for pair in witness_path.windows(2) {
        assert_polygon_segment_valid(scene, pair[0], pair[1], fixture);
    }

    let actual_cost = polyline_length(witness_path);
    assert!(
        (actual_cost - expected_cost).abs() <= POLYGON_EPSILON,
        "polygon witness path for the {fixture} fixture should preserve exact Euclidean cost: expected {expected_cost}, got {actual_cost}"
    );
}

#[allow(dead_code)]
pub fn assert_navmesh_exact_path_cost(
    navmesh: &Navmesh,
    query: NavmeshQuery,
    expected_cost: f64,
    witness_path: &[Point2],
    fixture: &str,
) {
    assert_eq!(
        witness_path.first(),
        Some(&query.start),
        "navmesh witness path for the {fixture} fixture should start at the query start"
    );
    assert_eq!(
        witness_path.last(),
        Some(&query.goal),
        "navmesh witness path for the {fixture} fixture should end at the query goal"
    );

    assert!(
        navmesh.path_is_walkable(witness_path),
        "navmesh witness path for the {fixture} fixture should stay inside navmesh coverage"
    );

    let actual_cost = polyline_length(witness_path);
    assert!(
        (actual_cost - expected_cost).abs() <= POLYGON_EPSILON,
        "navmesh witness path for the {fixture} fixture should preserve exact Euclidean cost: expected {expected_cost}, got {actual_cost}"
    );
}

#[allow(dead_code)]
pub fn expect_found_polygon_path<'a>(
    result: &'a PolygonOutcome,
    algorithm: &str,
    fixture: &str,
) -> &'a PolygonPath {
    let outcome = result;
    assert!(
        outcome.is_found(),
        "{algorithm} should find the {fixture} fixture"
    );

    outcome.path().unwrap_or_else(|| {
        panic!("{algorithm} should return a polygon path for the {fixture} fixture")
    })
}

#[allow(dead_code)]
pub fn expect_found_navmesh_path<'a>(
    result: &'a NavmeshOutcome,
    algorithm: &str,
    fixture: &str,
) -> &'a NavmeshPath {
    let outcome = result;
    assert!(
        outcome.is_found(),
        "{algorithm} should find the {fixture} fixture"
    );

    outcome.path().unwrap_or_else(|| {
        panic!("{algorithm} should return a navmesh path for the {fixture} fixture")
    })
}

#[allow(dead_code)]
pub fn assert_polygon_search_exact_cost(
    result: &PolygonOutcome,
    expected_cost: f64,
    algorithm: &str,
    fixture: &str,
) {
    let actual_cost = result.cost().unwrap_or_else(|| {
        panic!("{algorithm} should report a path cost for the {fixture} fixture")
    });
    assert!(
        (actual_cost - expected_cost).abs() <= POLYGON_EPSILON,
        "{algorithm} should preserve exact polygon cost for the {fixture} fixture: expected {expected_cost}, got {actual_cost}"
    );
}

#[allow(dead_code)]
pub fn assert_navmesh_search_exact_cost(
    result: &NavmeshOutcome,
    expected_cost: f64,
    algorithm: &str,
    fixture: &str,
) {
    let actual_cost = result.cost().unwrap_or_else(|| {
        panic!("{algorithm} should report a navmesh path cost for the {fixture} fixture")
    });
    assert!(
        (actual_cost - expected_cost).abs() <= POLYGON_EPSILON,
        "{algorithm} should preserve exact navmesh cost for the {fixture} fixture: expected {expected_cost}, got {actual_cost}"
    );
}

#[allow(dead_code)]
pub fn assert_polygon_search_no_path(result: &PolygonOutcome, algorithm: &str, fixture: &str) {
    let outcome = result;
    assert!(
        !outcome.is_found(),
        "{algorithm} should report no path for the {fixture} fixture"
    );
    assert!(
        outcome.path().is_none(),
        "{algorithm} should not return a bogus polygon path for the {fixture} fixture"
    );
    assert_eq!(
        outcome.cost(),
        None,
        "{algorithm} should not report a polygon path cost for the {fixture} fixture"
    );
}

#[allow(dead_code)]
pub fn assert_navmesh_search_no_path(result: &NavmeshOutcome, algorithm: &str, fixture: &str) {
    let outcome = result;
    assert!(
        !outcome.is_found(),
        "{algorithm} should report no navmesh path for the {fixture} fixture"
    );
    assert!(
        outcome.path().is_none(),
        "{algorithm} should not return a bogus navmesh path for the {fixture} fixture"
    );
    assert_eq!(
        outcome.cost(),
        None,
        "{algorithm} should not report a navmesh path cost for the {fixture} fixture"
    );
}

#[allow(dead_code)]
pub fn assert_polygon_path_valid(
    scene: &PolygonScene,
    request: PolygonSearchRequest,
    path: &[Point2],
    algorithm: &str,
    fixture: &str,
) {
    assert_eq!(
        path.first(),
        Some(&request.start),
        "{algorithm} polygon path for the {fixture} fixture should start at the request start"
    );
    assert_eq!(
        path.last(),
        Some(&request.goal),
        "{algorithm} polygon path for the {fixture} fixture should end at the request goal"
    );

    for pair in path.windows(2) {
        assert!(
            scene.segment_is_walkable(pair[0], pair[1]),
            "{algorithm} polygon path for the {fixture} fixture should stay in free space or valid boundary contact"
        );
    }
}

#[allow(dead_code)]
pub fn assert_navmesh_path_valid(
    navmesh: &Navmesh,
    query: NavmeshQuery,
    path: &[Point2],
    algorithm: &str,
    fixture: &str,
) {
    assert_eq!(
        path.first(),
        Some(&query.start),
        "{algorithm} navmesh path for the {fixture} fixture should start at the query start"
    );
    assert_eq!(
        path.last(),
        Some(&query.goal),
        "{algorithm} navmesh path for the {fixture} fixture should end at the query goal"
    );

    assert!(
        navmesh.path_is_walkable(path),
        "{algorithm} navmesh path for the {fixture} fixture should stay inside navmesh coverage"
    );
}

#[allow(dead_code)]
pub fn assert_polygon_no_path_proof(
    scene: &PolygonScene,
    request: PolygonSearchRequest,
    proof: NoPathProof,
    fixture: &str,
) {
    assert_polygon_scene_valid(scene, request, fixture);

    match proof {
        NoPathProof::BoundarySeparator {
            obstacle_index,
            axis,
        } => {
            let obstacle = scene.obstacles.get(obstacle_index).unwrap_or_else(|| {
                panic!("polygon no-path proof for the {fixture} fixture should reference a real obstacle")
            });

            let (min_x, max_x, min_y, max_y) = polygon_bounds(obstacle.vertices());
            match axis {
                SeparationAxis::Vertical => {
                    assert!(
                        (min_y - scene.world_bounds.min.y).abs() <= POLYGON_EPSILON,
                        "vertical separator for the {fixture} fixture should touch the bottom world boundary"
                    );
                    assert!(
                        (max_y - scene.world_bounds.max.y).abs() <= POLYGON_EPSILON,
                        "vertical separator for the {fixture} fixture should touch the top world boundary"
                    );
                    let start_left = request.start.x < min_x;
                    let goal_left = request.goal.x < min_x;
                    let start_right = request.start.x > max_x;
                    let goal_right = request.goal.x > max_x;
                    assert!(
                        (start_left && goal_right) || (start_right && goal_left),
                        "vertical separator for the {fixture} fixture should place start and goal on opposite sides"
                    );
                }
                SeparationAxis::Horizontal => {
                    assert!(
                        (min_x - scene.world_bounds.min.x).abs() <= POLYGON_EPSILON,
                        "horizontal separator for the {fixture} fixture should touch the left world boundary"
                    );
                    assert!(
                        (max_x - scene.world_bounds.max.x).abs() <= POLYGON_EPSILON,
                        "horizontal separator for the {fixture} fixture should touch the right world boundary"
                    );
                    let start_below = request.start.y < min_y;
                    let goal_below = request.goal.y < min_y;
                    let start_above = request.start.y > max_y;
                    let goal_above = request.goal.y > max_y;
                    assert!(
                        (start_below && goal_above) || (start_above && goal_below),
                        "horizontal separator for the {fixture} fixture should place start and goal on opposite sides"
                    );
                }
            }
        }
    }
}

fn assert_polygon_segment_valid(scene: &PolygonScene, start: Point2, end: Point2, fixture: &str) {
    let sample_count = 128usize;
    for sample_index in 0..=sample_count {
        let t = sample_index as f64 / sample_count as f64;
        let point = Point2::new(
            start.x + ((end.x - start.x) * t),
            start.y + ((end.y - start.y) * t),
        );
        assert!(
            scene.world_bounds.contains(point),
            "polygon witness path for the {fixture} fixture should stay inside world bounds"
        );
        assert!(
            scene.is_walkable(point) || point_on_any_obstacle_boundary(scene, point),
            "polygon witness path for the {fixture} fixture should not enter obstacle interior"
        );
    }
}

fn point_on_any_obstacle_boundary(scene: &PolygonScene, point: Point2) -> bool {
    scene.obstacles.iter().any(|obstacle| {
        polygon_edges(obstacle.vertices()).any(|(start, end)| point_on_segment(point, start, end))
    })
}

fn polyline_length(path: &[Point2]) -> f64 {
    path.windows(2)
        .map(|pair| pair[0].distance_to(pair[1]))
        .sum()
}

fn polygon_bounds(vertices: &[Point2]) -> (f64, f64, f64, f64) {
    let min_x = vertices
        .iter()
        .map(|vertex| vertex.x)
        .fold(f64::INFINITY, f64::min);
    let max_x = vertices
        .iter()
        .map(|vertex| vertex.x)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_y = vertices
        .iter()
        .map(|vertex| vertex.y)
        .fold(f64::INFINITY, f64::min);
    let max_y = vertices
        .iter()
        .map(|vertex| vertex.y)
        .fold(f64::NEG_INFINITY, f64::max);
    (min_x, max_x, min_y, max_y)
}

fn polygon_edges(vertices: &[Point2]) -> impl Iterator<Item = (Point2, Point2)> + '_ {
    vertices
        .iter()
        .copied()
        .zip(vertices.iter().copied().cycle().skip(1))
        .take(vertices.len())
}

fn point_on_segment(point: Point2, start: Point2, end: Point2) -> bool {
    let cross =
        ((point.y - start.y) * (end.x - start.x)) - ((point.x - start.x) * (end.y - start.y));
    if cross.abs() > POLYGON_EPSILON {
        return false;
    }

    let dot = ((point.x - start.x) * (end.x - start.x)) + ((point.y - start.y) * (end.y - start.y));
    if dot < -POLYGON_EPSILON {
        return false;
    }

    let length_sq =
        ((end.x - start.x) * (end.x - start.x)) + ((end.y - start.y) * (end.y - start.y));
    dot <= length_sq + POLYGON_EPSILON
}
