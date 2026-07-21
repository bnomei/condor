use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use condor::benchmark_scenario_pack::load_story_grid_lab_pack;
use condor::{
    AStar, Cell, Grid, HPAStarBuilder, HierarchicalGridBuildError, HierarchicalGridBuilder,
    Pathfinder, Point, PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
    SearchRequest,
};
use serde_json::Value;

#[path = "../examples/capture_preprocessed_grid_report.rs"]
#[allow(dead_code)]
mod capture_preprocessed_grid_report;

#[test]
fn hpa_star_builder_preprocesses_through_neutral_contract() {
    let mut grid = Grid::new(6, 4).expect("grid dimensions are valid");
    grid.set_cell(Point::new(1, 1), Cell::Blocked)
        .expect("point is in bounds");
    grid.set_cell(Point::new(4, 2), Cell::Blocked)
        .expect("point is in bounds");

    let builder = HPAStarBuilder::new(3).expect("cluster size is positive");
    let prepared = <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(&builder, &grid)
        .expect("hpa-star should preprocess through neutral contract");

    assert_eq!(
        <HPAStarBuilder as PreprocessedGridBuilder>::name(&builder),
        "hpa-star"
    );
    assert_eq!(prepared.name(), "hpa-star");

    let metadata = *prepared.metadata();
    assert_eq!(metadata.builder_name, "hpa-star");
    assert_eq!(metadata.query_algorithm, "hpa-star");
    assert_eq!(metadata.width, 6);
    assert_eq!(metadata.height, 4);
    assert_eq!(metadata.cell_count, 24);
    assert_eq!(metadata.walkable_cell_count, 22);
    assert_eq!(metadata.blocked_cell_count, 2);
    assert_eq!(metadata.movement_model, "4-way");
    assert_eq!(metadata.cost_model, "uniform");

    let request = SearchRequest::new(Point::new(0, 0), Point::new(5, 3));
    let result =
        PreparedGridSearch::search(&prepared, request).expect("test request should be valid");

    assert!(result.is_found());
    assert_eq!(*prepared.metadata(), metadata);
    assert!(result.stats().visited_nodes > 0);
    assert!(result.path().map(|path| path.cost()).is_some());

    let path = result.path().expect("path should exist");
    assert_eq!(path.start(), request.start);
    assert_eq!(path.goal(), request.goal);
    assert!(prepared.grid().path_is_walkable(path.steps()));
}

#[test]
fn hpa_star_neutral_adapter_matches_existing_hierarchical_entrypoint() {
    let grid = Grid::new(7, 3).expect("grid dimensions are valid");
    let request = SearchRequest::new(Point::new(0, 1), Point::new(6, 1));
    let builder = HPAStarBuilder::new(2).expect("cluster size is positive");

    let neutral = <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(&builder, &grid)
        .expect("hpa-star should preprocess through neutral contract");
    let hierarchical = <HPAStarBuilder as HierarchicalGridBuilder>::preprocess(&builder, &grid)
        .expect("hpa-star should preprocess through hierarchical contract");

    assert_eq!(
        PreparedGridSearch::search(&neutral, request),
        condor::PreparedHierarchicalGrid::search(&hierarchical, request)
    );
}

#[test]
fn hpa_star_rejects_weighted_grids_before_reporting_unit_cost_paths() {
    let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
    grid.set_traversal_cost(Point::new(1, 0), 5)
        .expect("walkable weighted cell should accept positive cost");
    let builder = HPAStarBuilder::new(1).expect("cluster size is positive");

    let neutral_error =
        match <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(&builder, &grid) {
            Ok(_) => panic!("neutral HPA* adapter should reject weighted grids"),
            Err(error) => error,
        };
    assert_eq!(
        neutral_error,
        PreprocessedGridBuildError::Hierarchical(HierarchicalGridBuildError::NonUniformCost {
            point: Point::new(1, 0),
            cost: 5,
        })
    );

    let hierarchical_error =
        match <HPAStarBuilder as HierarchicalGridBuilder>::preprocess(&builder, &grid) {
            Ok(_) => panic!("hierarchical HPA* builder should reject weighted grids"),
            Err(error) => error,
        };
    assert_eq!(
        hierarchical_error,
        HierarchicalGridBuildError::NonUniformCost {
            point: Point::new(1, 0),
            cost: 5,
        }
    );
}

#[test]
fn hpa_star_neutral_adapter_returns_normal_not_found_result() {
    let mut grid = Grid::new(5, 1).expect("grid dimensions are valid");
    grid.set_cell(Point::new(2, 0), Cell::Blocked)
        .expect("point is in bounds");

    let builder = HPAStarBuilder::new(2).expect("cluster size is positive");
    let prepared = <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(&builder, &grid)
        .expect("hpa-star should preprocess through neutral contract");

    let result = PreparedGridSearch::search(
        &prepared,
        SearchRequest::new(Point::new(0, 0), Point::new(4, 0)),
    )
    .expect("test request should be valid");

    assert!(!result.is_found());
    assert!(result.path().is_none());
    assert_eq!(result.path().map(|path| path.cost()), None);
}

#[test]
fn hpa_star_adapter_does_not_replace_online_pathfinder_surface() {
    let grid = Grid::new(3, 1).expect("grid dimensions are valid");
    let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));

    let online = condor::AStar
        .search(&grid, request)
        .expect("test request should be valid");
    let prepared = <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(
        &HPAStarBuilder::new(1).expect("cluster size is positive"),
        &grid,
    )
    .expect("hpa-star should preprocess through neutral contract");
    let prepared_result =
        PreparedGridSearch::search(&prepared, request).expect("test request should be valid");

    assert!(online.is_found());
    assert!(prepared_result.is_found());
    assert_eq!(
        online.path().map(|path| path.cost()),
        prepared_result.path().map(|path| path.cost())
    );
}

#[test]
fn hpa_star_matches_astar_path_costs_on_story_grid_lab_maps() {
    // Regression: sparse long-opening entrances produced multi-hop suboptimality
    // on warehouse/rooms. Cluster size 8 matches the multi-query capture default.
    let pack = load_story_grid_lab_pack().expect("story grid lab pack loads");
    let builder = HPAStarBuilder::new(8).expect("cluster size is positive");

    let families = [
        "story-open-field",
        "story-rooms-doors",
        "story-warehouse",
        "story-comb-traps",
        "story-choke",
        "story-maze",
    ];
    for family in families {
        let scenarios: Vec<_> = pack
            .scenarios
            .iter()
            .filter(|s| s.family == family)
            .collect();
        assert!(
            !scenarios.is_empty(),
            "expected scenarios for family {family}"
        );
        let prepared =
            <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(&builder, &scenarios[0].grid)
                .expect("hpa preprocess");
        for scenario in scenarios {
            let online = AStar
                .search(&scenario.grid, scenario.request)
                .expect("test request should be valid");
            let hpa = PreparedGridSearch::search(&prepared, scenario.request)
                .expect("fixture request should be valid");
            assert!(
                online.is_found() && hpa.is_found(),
                "{} should be found by both solvers",
                scenario.scenario_id
            );
            assert_eq!(
                online.path().map(|path| path.cost()),
                hpa.path().map(|path| path.cost()),
                "HPA* path cost must match A* on {} (cluster_size=8)",
                scenario.scenario_id
            );
        }
    }
}

#[test]
fn preprocessed_grid_capture_report_matches_checked_in_artifact_after_normalizing_runtime_fields() {
    let output_path = temp_output_path("preprocessed-grid-report");
    capture_preprocessed_grid_report::capture_report(&output_path)
        .expect("preprocessed grid report capture should succeed");

    let generated_raw =
        fs::read_to_string(&output_path).expect("generated report should be readable");
    let checked_in_raw = fs::read_to_string(
        repository_root()
            .join("artifacts/benchmark-reports/static-prepared-grid-foundation-v0.json"),
    )
    .expect("checked-in prepared-grid report should be readable");

    let mut generated: Value =
        serde_json::from_str(&generated_raw).expect("generated report should parse as JSON");
    let mut checked_in: Value =
        serde_json::from_str(&checked_in_raw).expect("checked-in report should parse as JSON");

    normalize_preprocessed_grid_report(&mut generated);
    normalize_preprocessed_grid_report(&mut checked_in);

    assert_eq!(
        generated, checked_in,
        "capture_preprocessed_grid_report should match the checked-in artifact"
    );

    fs::remove_file(output_path).expect("temporary report should be removable");
}

fn normalize_preprocessed_grid_report(report: &mut Value) {
    report["captured_at_epoch_seconds"] = Value::from(0);

    for scenario in report["scenarios"]
        .as_array_mut()
        .expect("report scenarios should be an array")
    {
        scenario["build_timing_ns"] = Value::from(0);
        scenario["query_timing_ns"] = Value::from(0);
    }
}

fn temp_output_path(prefix: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be valid")
        .as_nanos();

    std::env::temp_dir().join(format!("{prefix}-{unique}.json"))
}

fn repository_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if manifest_dir.join("artifacts").exists() {
        manifest_dir
    } else {
        manifest_dir
            .parent()
            .and_then(std::path::Path::parent)
            .expect("workspace crates should be nested two levels below repository root")
            .to_path_buf()
    }
}
