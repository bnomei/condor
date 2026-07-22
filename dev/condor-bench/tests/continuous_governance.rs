use std::path::{Path, PathBuf};

// Comparator support retains its temporary root include until T008.
#[path = "../examples/compare_benchmark_reports.rs"]
#[allow(dead_code)]
mod compare_benchmark_reports;

use compare_benchmark_reports::benchmark_report_support::{load_report, validate_portfolio};

#[test]
fn continuous_cross_algorithm_portfolio_validates_and_renders() {
    let artifacts_root = repository_root().join("artifacts/benchmark-reports");
    let visibility_graph_path =
        artifacts_root.join("visibility-graph-polygon-scene-pack-v0-alpha.json");
    let topological_fracture_search_path =
        artifacts_root.join("topological-fracture-search-polygon-scene-pack-v0-alpha.json");

    let visibility_graph =
        load_report(&visibility_graph_path).expect("visibility-graph report should load");
    let topological_fracture_search = load_report(&topological_fracture_search_path)
        .expect("topological-fracture-search report should load");

    validate_portfolio(&[
        visibility_graph.clone(),
        topological_fracture_search.clone(),
    ])
    .expect("continuous cross-algorithm reports should validate");

    let markdown = compare_benchmark_reports::render_comparison(
        &visibility_graph,
        &topological_fracture_search,
    )
    .expect("continuous comparison should render");

    assert!(markdown.contains("Pack: `polygon-scene-pack-v0-alpha`"));
    assert!(markdown.contains("Left: `visibility-graph`"));
    assert!(markdown.contains("Right: `topological-fracture-search`"));
    assert!(markdown.contains("`visibility-graph` faster on `6` scenarios"));
    assert!(markdown.contains("path-result consistency confirmed on `6/6` scenarios"));
}

fn repository_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if manifest_dir.join("artifacts").exists() {
        manifest_dir
    } else {
        manifest_dir
            .parent()
            .and_then(Path::parent)
            .expect("workspace crates should be nested two levels below repository root")
            .to_path_buf()
    }
}

#[test]
fn continuous_governance_smoke_tracks_direct_solver_work_without_the_facade() {
    use condor_core::SearchVisitStats;
    use condor_geometry::{
        Point2, PolygonScene, PolygonSearchRequest, WorldBounds, continuous::PolygonPathfinder,
        topological_fracture_search::TopologicalFractureSearch,
    };

    let scene = PolygonScene {
        world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0)),
        obstacles: Vec::new(),
    };
    let request = PolygonSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 2.5));
    let outcome = TopologicalFractureSearch
        .search(&scene, request)
        .expect("fixture-free governance request is valid");

    assert!(outcome.is_found());
    assert!(outcome.stats().visited_nodes() > 0);
}
