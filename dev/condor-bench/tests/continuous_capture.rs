//! Continuous **capture** lane: polygonal and navmesh report assembly.
//!
//! Validates capture selection for visibility-graph / continuous packs and
//! navmesh/shortest-path-map writers that materialize shared benchmark-report
//! JSON under the evidence output root (`target/condor/` by default).

use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use condor::polygonal::load_polygon_scene_pack;
use condor::{PolygonPathfinder, VisibilityGraph};
use condor_bench::{benchmark_report_support, capture_benchmark_report};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

#[path = "continuous_capture/shortest_path_map.rs"]
mod shortest_path_map;

#[path = "continuous_capture/navmesh.rs"]
mod navmesh;

#[test]
fn capture_selection_supports_continuous_algorithms() {
    let continuous_selection =
        capture_benchmark_report::capture_selection_from_args(&["continuous".to_string()])
            .expect("continuous selection");
    assert_eq!(
        continuous_selection.pack_kind,
        capture_benchmark_report::PackKind::Continuous
    );
    assert_eq!(
        continuous_selection.algorithm,
        capture_benchmark_report::AlgorithmKind::VisibilityGraph
    );

    let inferred_visibility =
        capture_benchmark_report::capture_selection_from_args(&["visibility-graph".to_string()])
            .expect("visibility graph should infer continuous pack");
    assert_eq!(
        inferred_visibility.pack_kind,
        capture_benchmark_report::PackKind::Continuous
    );
    assert_eq!(
        inferred_visibility.algorithm,
        capture_benchmark_report::AlgorithmKind::VisibilityGraph
    );

    let explicit_tfs = capture_benchmark_report::capture_selection_from_args(&[
        "continuous".to_string(),
        "topological-fracture-search".to_string(),
    ])
    .expect("continuous TFS should be valid");
    assert_eq!(
        explicit_tfs.pack_kind,
        capture_benchmark_report::PackKind::Continuous
    );
    assert_eq!(
        explicit_tfs.algorithm,
        capture_benchmark_report::AlgorithmKind::TopologicalFractureSearch
    );
}

#[test]
fn continuous_capture_report_matches_polygon_pack_results() {
    let criterion_root = fresh_temp_dir("continuous-capture-root");
    let output_root = fresh_temp_dir("continuous-capture-output");
    let output_path = output_root.join("visibility-graph-polygon-scene-pack-v0-alpha.json");
    let pack = load_polygon_scene_pack().expect("polygon scene pack should load");

    let expected_path_costs = pack
        .scenes
        .iter()
        .map(|fixture| {
            (
                fixture.scene_id.clone(),
                VisibilityGraph
                    .search(&fixture.scene, fixture.request)
                    .expect("test request should be valid")
                    .path()
                    .map(|path| path.cost()),
            )
        })
        .collect::<BTreeMap<_, _>>();

    let expected_timings = pack
        .scenes
        .iter()
        .enumerate()
        .map(|(index, fixture)| {
            let slope = 80_000.0 + (index as f64 * 12_500.0);
            write_estimates(
                &criterion_root,
                &fixture.benchmark_id("visibility-graph"),
                slope,
            );
            (fixture.scene_id.clone(), slope)
        })
        .collect::<BTreeMap<_, _>>();

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::Continuous,
        capture_benchmark_report::AlgorithmKind::VisibilityGraph,
        &criterion_root,
        &output_path,
    )
    .expect("continuous report should capture");

    let report =
        benchmark_report_support::load_report(&output_path).expect("report should parse cleanly");
    assert_eq!(report.algorithm, "visibility-graph");
    assert_eq!(report.pack_id, "polygon-scene-pack-v0-alpha");
    assert_eq!(report.manifest_path, "fixtures/polygon_scene_pack_v0.toml");
    assert_eq!(report.scenarios.len(), 6);

    for scenario in &report.scenarios {
        assert_eq!(scenario.width, None);
        assert_eq!(scenario.height, None);
        assert_eq!(scenario.cost_model, "euclidean-exact");
        assert_eq!(scenario.movement_model, "continuous-2d");
        match (
            scenario.path_cost,
            expected_path_costs
                .get(&scenario.scenario_id)
                .copied()
                .flatten(),
        ) {
            (None, None) => {}
            (Some(actual), Some(expected)) => {
                assert!(
                    (actual - expected).abs() <= 1e-9,
                    "path cost mismatch for '{}' (actual {actual}, expected {expected})",
                    scenario.scenario_id
                );
            }
            (actual, expected) => {
                panic!(
                    "path cost presence mismatch for '{}' ({actual:?} vs {expected:?})",
                    scenario.scenario_id
                );
            }
        }
        assert_eq!(
            scenario.slope_point_estimate_ns(),
            expected_timings[&scenario.scenario_id]
        );
    }

    cleanup_temp_dir(&criterion_root);
    cleanup_temp_dir(&output_root);
}

#[test]
fn continuous_portfolio_validation_allows_algorithm_specific_benchmark_ids() {
    let criterion_root = fresh_temp_dir("continuous-portfolio-root");
    let output_root = fresh_temp_dir("continuous-portfolio-output");
    let visibility_output = output_root.join("visibility-graph-polygon-scene-pack-v0-alpha.json");
    let tfs_output =
        output_root.join("topological-fracture-search-polygon-scene-pack-v0-alpha.json");
    let pack = load_polygon_scene_pack().expect("polygon scene pack should load");

    for (index, fixture) in pack.scenes.iter().enumerate() {
        write_estimates(
            &criterion_root,
            &fixture.benchmark_id("visibility-graph"),
            90_000.0 + (index as f64 * 7_500.0),
        );
        write_estimates(
            &criterion_root,
            &fixture.benchmark_id("topological-fracture-search"),
            110_000.0 + (index as f64 * 8_500.0),
        );
    }

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::Continuous,
        capture_benchmark_report::AlgorithmKind::VisibilityGraph,
        &criterion_root,
        &visibility_output,
    )
    .expect("visibility graph report should capture");
    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::Continuous,
        capture_benchmark_report::AlgorithmKind::TopologicalFractureSearch,
        &criterion_root,
        &tfs_output,
    )
    .expect("topological fracture search report should capture");

    let visibility =
        benchmark_report_support::load_report(&visibility_output).expect("visibility report");
    let tfs = benchmark_report_support::load_report(&tfs_output).expect("tfs report");

    benchmark_report_support::validate_portfolio(&[visibility, tfs])
        .expect("continuous portfolio validation should compare scenario identity, not algorithm-specific benchmark ids");

    cleanup_temp_dir(&criterion_root);
    cleanup_temp_dir(&output_root);
}

fn fresh_temp_dir(label: &str) -> PathBuf {
    let path = env::temp_dir().join(format!(
        "condor-continuous-benchmark-capture-{label}-{}",
        NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).expect("temp dir should be created");
    path
}

fn cleanup_temp_dir(path: &Path) {
    if path.exists() {
        fs::remove_dir_all(path).expect("temp dir should be removed");
    }
}

fn write_estimates(root: &Path, benchmark_id: &str, slope_point_estimate: f64) {
    let estimates_path = root
        .join(benchmark_id.replace('/', "_"))
        .join("new")
        .join("estimates.json");
    fs::create_dir_all(
        estimates_path
            .parent()
            .expect("estimates.json parent directory should exist"),
    )
    .expect("criterion estimate directory should be created");

    let median_point_estimate = slope_point_estimate - 2_500.0;
    let estimates = format!(
        r#"{{
  "median": {{
    "confidence_interval": {{
      "lower_bound": {median_lower},
      "upper_bound": {median_upper}
    }},
    "point_estimate": {median}
  }},
  "slope": {{
    "confidence_interval": {{
      "lower_bound": {slope_lower},
      "upper_bound": {slope_upper}
    }},
    "point_estimate": {slope}
  }}
}}"#,
        median_lower = median_point_estimate - 500.0,
        median_upper = median_point_estimate + 500.0,
        median = median_point_estimate,
        slope_lower = slope_point_estimate - 1_000.0,
        slope_upper = slope_point_estimate + 1_000.0,
        slope = slope_point_estimate,
    );
    fs::write(&estimates_path, estimates).expect("estimates should be written");
    fs::write(
        estimates_path.with_file_name("benchmark.json"),
        format!(r#"{{"full_id":"{benchmark_id}"}}"#),
    )
    .expect("benchmark identity should be written");
}

#[test]
fn capture_selection_supports_continuous_stress_pack() {
    let selection = capture_benchmark_report::capture_selection_from_args(&[
        "continuous-stress".to_string(),
        "topological-fracture-search".to_string(),
    ])
    .expect("continuous-stress selection");
    assert_eq!(
        selection.pack_kind,
        capture_benchmark_report::PackKind::ContinuousStress
    );
    assert_eq!(
        selection.algorithm,
        capture_benchmark_report::AlgorithmKind::TopologicalFractureSearch
    );
}

#[test]
fn continuous_stress_portfolio_validation() {
    use condor::polygonal::load_polygon_scene_stress_pack;

    let criterion_root = fresh_temp_dir("continuous-stress-portfolio-root");
    let output_root = fresh_temp_dir("continuous-stress-portfolio-output");
    let visibility_output =
        output_root.join("visibility-graph-polygon-scene-stress-pack-v0-alpha.json");
    let tfs_output =
        output_root.join("topological-fracture-search-polygon-scene-stress-pack-v0-alpha.json");
    let pack = load_polygon_scene_stress_pack().expect("stress pack loads");

    for (index, fixture) in pack.scenes.iter().enumerate() {
        write_estimates(
            &criterion_root,
            &fixture.benchmark_id("visibility-graph"),
            100_000.0 + (index as f64 * 5_000.0),
        );
        write_estimates(
            &criterion_root,
            &fixture.benchmark_id("topological-fracture-search"),
            150_000.0 + (index as f64 * 6_000.0),
        );
    }

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::ContinuousStress,
        capture_benchmark_report::AlgorithmKind::VisibilityGraph,
        &criterion_root,
        &visibility_output,
    )
    .expect("vg stress report");
    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::ContinuousStress,
        capture_benchmark_report::AlgorithmKind::TopologicalFractureSearch,
        &criterion_root,
        &tfs_output,
    )
    .expect("tfs stress report");

    let visibility =
        benchmark_report_support::load_report(&visibility_output).expect("visibility report");
    let tfs = benchmark_report_support::load_report(&tfs_output).expect("tfs report");
    assert_eq!(visibility.pack_id, "polygon-scene-stress-pack-v0-alpha");
    assert_eq!(
        visibility.manifest_path,
        "fixtures/polygon_scene_stress_pack_v0.toml"
    );
    assert_eq!(visibility.scenarios.len(), pack.scenes.len());

    benchmark_report_support::validate_portfolio(&[visibility, tfs])
        .expect("stress portfolio should validate");

    cleanup_temp_dir(&criterion_root);
    cleanup_temp_dir(&output_root);
}

#[test]
fn continuous_capture_smoke_uses_the_direct_geometry_result_contract() {
    use condor_core::SearchPathCost;
    use condor_geometry::{
        Point2, PolygonScene, PolygonSearchRequest, WorldBounds, continuous::PolygonPathfinder,
        visibility_graph::VisibilityGraph,
    };

    let scene = PolygonScene {
        world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(8.0, 8.0)),
        obstacles: Vec::new(),
    };
    let request = PolygonSearchRequest::new(Point2::new(1.0, 1.0), Point2::new(4.0, 5.0));
    let outcome = VisibilityGraph
        .search(&scene, request)
        .expect("fixture-free capture request is valid");
    let path = outcome
        .path()
        .expect("fixture-free scene has a direct path");

    assert_eq!(path.points(), &[request.start, request.goal]);
    assert!((path.path_cost() - 5.0).abs() <= 1e-9);
}
