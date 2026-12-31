use std::{
    fs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use condor_bench::consumer_surface_index::{
    ConsumerSurfaceDomain, ConsumerSurfaceIndex, ConsumerSurfaceKind,
};
use condor_bench::public_surface_audit::PublicSurfaceAudit;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct ConsumerSurfaceIndexRow {
    packet_id: String,
    domain: String,
    kind: String,
    doc_path: String,
    rust_entrypoint: Option<String>,
    example_command: Option<String>,
    evidence_id: Option<String>,
    rationale: String,
}

#[test]
fn consumer_surface_index_covers_current_packet_set() {
    let catalog = ConsumerSurfaceIndex::catalog();
    assert_eq!(catalog.len(), 30);

    let solver_portfolio_rows = catalog
        .iter()
        .filter(|row| row.domain() == ConsumerSurfaceDomain::SolverPortfolio)
        .count();
    let benchmarking_rows = catalog
        .iter()
        .filter(|row| row.domain() == ConsumerSurfaceDomain::Benchmarking)
        .count();
    let replanning_rows = catalog
        .iter()
        .filter(|row| row.domain() == ConsumerSurfaceDomain::Replanning)
        .count();

    assert_eq!(solver_portfolio_rows, 4);
    assert_eq!(benchmarking_rows, 1);
    assert_eq!(replanning_rows, 1);

    for (id, name, example) in [
        ("door-atlas-v0", "DoorAtlas", "route_previews"),
        ("edit-band-v0", "EditBand", "route_previews"),
        ("route-pins-v0", "RoutePins", "route_pins"),
        ("toll-windows-v0", "TollWindows", "toll_windows"),
        ("yen-k-shortest-v0", "YenKShortest", "patrol_routes"),
        ("door-cuts-v0", "DoorCuts", "door_cuts"),
        ("turn-budget-v0", "TurnBudget", "turn_budget"),
        ("backup-routes-v0", "BackupRoutes", "backup_routes -- ferry"),
        (
            "canonical-astar-field-v0",
            "CanonicalAStarField",
            "canonical_astar_field",
        ),
        ("load-split-v0", "LoadSplit", "load_split"),
        (
            "repairable-astar-field-v0",
            "RepairableAStarField",
            "repairable_astar_field",
        ),
        ("door-visits-v0", "DoorVisits", "door_visits"),
        (
            "shortest-path-count-v0",
            "ShortestPathCount",
            "count_escapes",
        ),
        ("fare-menu-v0", "FareMenu", "exact_fares"),
        ("all-optimal-paths-v0", "AllOptimalPaths", "courier_walks"),
        ("route-classes-v0", "RouteClasses", "route_classes"),
        ("two-step-detours-v0", "TwoStepDetours", "two_step_detours"),
        (
            "mapf-target-assignment-v0",
            "MapfTargetAssignment",
            "mapf_target_assignment",
        ),
        ("bay-delays-v0", "BayDelays", "bay_delays"),
        (
            "departure-windows-v0",
            "DepartureWindows",
            "departure_windows",
        ),
        (
            "shortcut-waypoints-v0",
            "shortcut_waypoints",
            "shortcut_waypoints",
        ),
        (
            "reroute-after-closure-v0",
            "reroute_after_closure",
            "reroute_after_closure",
        ),
        ("route-clearance-v0", "RouteEdit", "route_clearance"),
        ("terrain-skeleton-v0", "TerrainSkeleton", "terrain_skeleton"),
    ] {
        let entry = catalog.iter().find(|row| row.packet_id() == id).unwrap();
        assert_eq!(entry.domain(), ConsumerSurfaceDomain::Grid);
        assert_eq!(entry.kind(), ConsumerSurfaceKind::Specialist);
        assert_eq!(entry.rust_entrypoint(), Some(name));
        let command =
            format!("cargo run --locked --no-default-features --features grid --example {example}");
        assert_eq!(entry.example_command(), Some(command.as_str()));
        assert_eq!(entry.evidence_id(), None);
        let audited = PublicSurfaceAudit::catalog()
            .iter()
            .find(|row| row.surface_name() == name)
            .unwrap();
        assert_eq!(audited.example_command(), entry.example_command());
        assert_eq!(audited.evidence_id(), None);
    }

    assert!(
        catalog.iter().any(|row| {
            row.packet_id() == "solver-portfolio-api-v0"
                && row.kind() == ConsumerSurfaceKind::RecommendationApi
        }),
        "index should include the solver portfolio recommendation api"
    );
    assert!(
        catalog.iter().any(|row| {
            row.packet_id() == "interpolated-replanning-capture-catalog-v0"
                && row.kind() == ConsumerSurfaceKind::CatalogExport
        }),
        "index should include the replanning capture catalog packet"
    );
    assert!(
        catalog.iter().any(|row| {
            row.packet_id() == "benchmark-progress-tracker-v0"
                && row.kind() == ConsumerSurfaceKind::CatalogExport
                && row.example_command()
                    == Some(
                        "cargo run -p condor-bench --example capture_benchmark_progress_tracker",
                    )
                && row.evidence_id() == Some("catalog:benchmark-progress-tracker-v0")
        }),
        "index should include the benchmark progress tracker export"
    );
}

#[test]
fn capture_consumer_surface_index_writes_json() {
    let output_path = temp_output_path();
    let status = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--example",
            "capture_consumer_surface_index",
            "--",
        ])
        .arg(&output_path)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("consumer surface export example should run");

    assert!(
        status.success(),
        "consumer surface export example should succeed"
    );

    let raw = fs::read_to_string(&output_path).expect("consumer surface export should be readable");
    let rows: Vec<ConsumerSurfaceIndexRow> =
        serde_json::from_str(&raw).expect("consumer surface export should parse as JSON");

    assert_eq!(rows.len(), ConsumerSurfaceIndex::catalog().len());
    for (row, entry) in rows.iter().zip(ConsumerSurfaceIndex::catalog()) {
        assert_eq!(row.packet_id, entry.packet_id());
        assert_eq!(row.domain, entry.domain().slug());
        assert_eq!(row.kind, entry.kind().slug());
        assert_eq!(row.rust_entrypoint.as_deref(), entry.rust_entrypoint());
        assert_eq!(row.example_command.as_deref(), entry.example_command());
        assert_eq!(row.evidence_id.as_deref(), entry.evidence_id());
        assert_eq!(row.rationale, entry.rationale());
    }
    assert!(rows.iter().all(|row| !row.rationale.is_empty()));

    let replanning = rows
        .iter()
        .find(|row| row.packet_id == "interpolated-replanning-capture-catalog-v0")
        .expect("export should include replanning capture catalog packet");
    assert_eq!(replanning.domain, "replanning");
    assert_eq!(replanning.kind, "catalog-export");
    assert_eq!(replanning.doc_path, "README.md");
    assert_eq!(
        replanning.rust_entrypoint.as_deref(),
        Some(
            "condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog::catalog"
        )
    );
    assert_eq!(
        replanning.evidence_id.as_deref(),
        Some("replanning-catalog:interpolated-replanning-capture-catalog-v0")
    );
    assert!(
        replanning
            .example_command
            .as_deref()
            .is_some_and(|command| command.contains("capture_interpolated_replanning_catalog"))
    );

    let benchmark_tracker = rows
        .iter()
        .find(|row| row.packet_id == "benchmark-progress-tracker-v0")
        .expect("export should include benchmark progress tracker packet");
    assert_eq!(benchmark_tracker.domain, "benchmarking");
    assert_eq!(benchmark_tracker.kind, "catalog-export");
    assert_eq!(
        benchmark_tracker.example_command.as_deref(),
        Some("cargo run -p condor-bench --example capture_benchmark_progress_tracker")
    );
    assert_eq!(
        benchmark_tracker.evidence_id.as_deref(),
        Some("catalog:benchmark-progress-tracker-v0")
    );

    fs::remove_file(output_path).expect("temporary export should be removable");
}

fn temp_output_path() -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be valid")
        .as_nanos();

    std::env::temp_dir().join(format!("consumer-surface-index-v0-{unique}.json"))
}
