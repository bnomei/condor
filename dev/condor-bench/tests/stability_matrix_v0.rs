use condor_bench::stability_matrix::{StabilityClass, StabilityMatrix};

#[test]
fn stability_matrix_values_stable() {
    let rows = StabilityMatrix::rows();
    assert!(
        rows.iter()
            .any(|row| row.surface == "Static grid search (AStar/Bfs)"
                && row.stability_class == StabilityClass::Stable)
    );
    assert!(
        rows.iter()
            .any(|row| row.surface == "Dynamic grid replanning (D* Lite)"
                && row.stability_class == StabilityClass::WatchOnly)
    );
    assert!(
        rows.iter()
            .any(|row| row.surface == "Consumer surface index discovery"
                && row.stability_class == StabilityClass::Supporting)
    );
    let dynamic_navmesh = rows
        .iter()
        .find(|row| row.surface == "Dynamic navmesh availability foundation")
        .expect("dynamic navmesh row missing");
    assert_eq!(dynamic_navmesh.stability_class, StabilityClass::Supporting);
    assert_eq!(dynamic_navmesh.entrypoint, "DynamicNavmeshState");
    assert!(
        dynamic_navmesh
            .note
            .expect("dynamic navmesh row should explain its limits")
            .contains("not repaired in place")
    );
    let prepared_baseline = rows
        .iter()
        .find(|row| row.surface == "Prepared static grid baseline (StaticPreparedGrid)")
        .expect("prepared baseline row missing");
    assert_eq!(
        prepared_baseline.stability_class,
        StabilityClass::Supporting
    );
    assert!(
        prepared_baseline
            .note
            .expect("prepared baseline should explain its maturity")
            .contains("not an acceleration claim")
    );
    let hpa_consumer = rows
        .iter()
        .find(|row| row.surface == "Prepared grid HPA* consumer (HPAStarBuilder)")
        .expect("prepared HPA* consumer row missing");
    assert_eq!(hpa_consumer.stability_class, StabilityClass::WatchOnly);
    assert!(
        hpa_consumer
            .note
            .expect("HPA* consumer should explain its maturity")
            .contains("first concrete prepared-grid consumer")
    );
    let mapf = rows
        .iter()
        .find(|row| row.surface == "MAPF foundation and starter baseline")
        .expect("MAPF row missing");
    assert_eq!(mapf.stability_class, StabilityClass::Supporting);
    assert_eq!(mapf.entrypoint, "condor::mapf");
    assert!(
        mapf.note
            .expect("MAPF row should explain its limits")
            .contains("bounded fixed-order starter baseline only")
    );
    let repeated_polygon = rows
        .iter()
        .find(|row| row.surface == "Repeated polygonal fixed-source queries")
        .expect("repeated polygonal row missing");
    assert_eq!(repeated_polygon.stability_class, StabilityClass::Supporting);
    assert_eq!(repeated_polygon.entrypoint, "ContinuousShortestPathMap");
    assert!(repeated_polygon.evidence.contains(
        &"target/condor/benchmark-reports/continuous-shortest-path-map-polygon-scene-pack-v0-alpha.json"
    ));
    let repeated_note = repeated_polygon
        .note
        .expect("repeated polygonal row should explain its limits");
    assert!(repeated_note.contains("Capture evidence exists"));
    assert!(!repeated_note.contains("does not yet track"));
    let benchmark_tracker = rows
        .iter()
        .find(|row| row.surface == "Benchmark progress tracker")
        .expect("benchmark progress tracker row missing");
    assert_eq!(
        benchmark_tracker.stability_class,
        StabilityClass::Supporting
    );
    assert_eq!(
        benchmark_tracker.entrypoint,
        "condor_bench::benchmark_progress_tracker::BenchmarkProgressTracker::rows"
    );
    assert!(
        benchmark_tracker
            .evidence
            .contains(&"target/condor/catalogs/benchmark-progress-tracker-v0.json")
    );
    assert!(
        benchmark_tracker
            .evidence
            .contains(&"cargo run -p condor-bench --example capture_benchmark_progress_tracker")
    );
    let watch_notes: Vec<_> = rows
        .iter()
        .filter(|row| row.stability_class == StabilityClass::WatchOnly)
        .filter_map(|row| row.note)
        .collect();
    assert!(watch_notes.len() >= 2);
}
