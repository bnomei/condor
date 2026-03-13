use std::path::Path;

#[path = "../examples/compare_benchmark_reports.rs"]
#[allow(dead_code)]
mod compare_benchmark_reports;

use compare_benchmark_reports::benchmark_report_support::{load_report, validate_portfolio};

#[test]
fn continuous_cross_algorithm_portfolio_validates_and_renders() {
    let visibility_graph = load_report(Path::new(
        "artifacts/benchmark-reports/visibility-graph-polygon-scene-pack-v0-alpha.json",
    ))
    .expect("visibility-graph report should load");
    let topological_fracture_search = load_report(Path::new(
        "artifacts/benchmark-reports/topological-fracture-search-polygon-scene-pack-v0-alpha.json",
    ))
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
