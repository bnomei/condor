use std::{
    fs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use condor_bench::solver_portfolio::SolverPortfolioCatalog;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct SolverPortfolioCatalogExportRow {
    use_case: String,
    solver: String,
    integration_surface: String,
    status: String,
    rationale: String,
    next_step: String,
}

#[test]
fn capture_solver_portfolio_catalog_writes_canonical_json() {
    let output_path = temp_output_path();
    let status = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "-p",
            "condor-bench",
            "--example",
            "capture_solver_portfolio_catalog",
            "--",
        ])
        .arg(&output_path)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("catalog export example should run");

    assert!(status.success(), "catalog export example should succeed");

    let raw = fs::read_to_string(&output_path).expect("catalog export should be readable");
    let rows: Vec<SolverPortfolioCatalogExportRow> =
        serde_json::from_str(&raw).expect("catalog export should parse as JSON");

    assert_eq!(
        rows.len(),
        SolverPortfolioCatalog::rows().len(),
        "export should contain every current use case"
    );
    let road = rows
        .iter()
        .find(|row| row.use_case == "road-routing")
        .expect("export should include road routing");
    assert_eq!(road.solver, "RoadDijkstra");
    assert_eq!(road.integration_surface, "RoadGraph");
    assert_eq!(road.status, "use-now");
    assert!(
        rows.iter()
            .all(|row| !row.rationale.is_empty() && !row.next_step.is_empty()),
        "every export row should preserve rationale and next-step guidance"
    );

    let interpolated = rows
        .iter()
        .find(|row| row.use_case == "interpolated-dynamic-replanning")
        .expect("export should include interpolated dynamic replanning");
    assert_eq!(interpolated.solver, "FieldDStar");
    assert_eq!(
        interpolated.integration_surface,
        "InterpolatedGridReplanner"
    );
    assert_eq!(interpolated.status, "watch");

    let navmesh = rows
        .iter()
        .find(|row| row.use_case == "exact-navmesh-routing")
        .expect("export should include exact navmesh routing");
    assert_eq!(navmesh.solver, "Polyanya");
    assert_eq!(navmesh.integration_surface, "NavmeshPathfinder");
    assert_eq!(navmesh.status, "use-now");

    let row = SolverPortfolioCatalog::rows()
        .iter()
        .find(|row| row.use_case() == navmesh.use_case)
        .expect("developer catalog should mirror the public navmesh recommendation");
    assert_eq!(row.solver(), navmesh.solver);
    assert_eq!(row.integration_surface(), navmesh.integration_surface);
    assert_eq!(row.status(), navmesh.status);
    assert_eq!(row.rationale(), navmesh.rationale);
    assert_eq!(row.next_step(), navmesh.next_step);

    fs::remove_file(output_path).expect("temporary export should be removable");
}

fn temp_output_path() -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be valid")
        .as_nanos();

    std::env::temp_dir().join(format!("solver-portfolio-catalog-export-v0-{unique}.json"))
}
