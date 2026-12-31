use condor_bench::public_surface_audit::{
    PublicSurfaceAudit, PublicSurfaceCategory, PublicSurfaceRole,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct PublicSurfaceAuditExportRow {
    surface_name: String,
    category: String,
    role: String,
    domain: String,
    source_path: String,
    primary_doc_path: String,
    example_command: Option<String>,
    evidence_id: Option<String>,
}

fn export_rows() -> Vec<PublicSurfaceAuditExportRow> {
    let rows = PublicSurfaceAudit::catalog()
        .iter()
        .copied()
        .map(|row| PublicSurfaceAuditExportRow {
            surface_name: row.surface_name().to_owned(),
            category: row.category().slug().to_owned(),
            role: row.role().slug().to_owned(),
            domain: row.domain().slug().to_owned(),
            source_path: row.source_path().to_owned(),
            primary_doc_path: row.primary_doc_path().to_owned(),
            example_command: row.example_command().map(str::to_owned),
            evidence_id: row.evidence_id().map(str::to_owned),
        })
        .collect::<Vec<_>>();

    let json = serde_json::to_string_pretty(&rows).expect("serialize public surface audit");
    serde_json::from_str(&json).expect("deserialize public surface audit")
}

#[test]
fn public_surface_audit_catalog_has_expected_surface_set() {
    let names = PublicSurfaceAudit::catalog()
        .iter()
        .map(|row| row.surface_name())
        .collect::<Vec<_>>();

    assert_eq!(
        names,
        vec![
            "Pathfinder",
            "AnyAnglePathfinder",
            "PolygonPathfinder",
            "NavmeshPathfinder",
            "ContinuousShortestPathMap",
            "GridReplanner",
            "InterpolatedGridReplanner",
            "InterpolatedMovingGoalReplanner",
            "PreparedNavmeshBuilder",
            "Bfs",
            "AStar",
            "BidirectionalBfs",
            "Dijkstra",
            "JumpPointSearch",
            "JpsPlusBuilder",
            "FlowFieldBuilder",
            "RectangularSymmetryReduction",
            "DoorAtlas",
            "EditBand",
            "RoutePins",
            "TollWindows",
            "YenKShortest",
            "DoorCuts",
            "TurnBudget",
            "BackupRoutes",
            "CanonicalAStarField",
            "LoadSplit",
            "RepairableAStarField",
            "DoorVisits",
            "ShortestPathCount",
            "FareMenu",
            "AllOptimalPaths",
            "RouteClasses",
            "TwoStepDetours",
            "MapfTargetAssignment",
            "BayDelays",
            "DepartureWindows",
            "shortcut_waypoints",
            "reroute_after_closure",
            "RouteEdit",
            "TerrainSkeleton",
            "ThetaStar",
            "LazyThetaStar",
            "Anya",
            "LifelongPlanningAStar",
            "DStarLite",
            "FieldDStar",
            "VisibilityGraph",
            "TopologicalFractureSearch",
            "Polyanya",
            "PolyanyaBuilder",
            "TRAStarBuilder",
            "TRAStarWaypointDatabasePolicyProfileBuilder",
            "SolverPortfolio::recommend",
            "SolverPortfolio::catalog",
            "Solver selection guide",
            "condor_bench::consumer_surface_index::ConsumerSurfaceIndex::catalog",
            "condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog::catalog",
        ]
    );
}

#[test]
fn public_surface_audit_category_split_remains_stable() {
    let rows = PublicSurfaceAudit::catalog();

    assert_eq!(
        rows.iter()
            .filter(|row| row.category() == PublicSurfaceCategory::ProblemModelApi)
            .count(),
        9
    );
    assert_eq!(
        rows.iter()
            .filter(|row| row.category() == PublicSurfaceCategory::DirectSolverEntrypoint)
            .count(),
        44
    );
    assert_eq!(
        rows.iter()
            .filter(|row| row.category() == PublicSurfaceCategory::Recommendation)
            .count(),
        1
    );
    assert_eq!(
        rows.iter()
            .filter(|row| row.category() == PublicSurfaceCategory::QuickReference)
            .count(),
        2
    );
    assert_eq!(
        rows.iter()
            .filter(|row| row.category() == PublicSurfaceCategory::Discovery)
            .count(),
        1
    );
    assert_eq!(
        rows.iter()
            .filter(|row| row.category() == PublicSurfaceCategory::CaptureReport)
            .count(),
        1
    );
    assert_eq!(
        rows.iter()
            .filter(|row| row.role() == PublicSurfaceRole::Primary)
            .count(),
        15
    );
}

#[test]
fn public_surface_audit_export_shape_remains_parseable() {
    let rows = export_rows();

    assert_eq!(rows.len(), 58);

    for (name, role, domain) in [
        ("DoorAtlas", "supporting", "grid"),
        ("EditBand", "supporting", "grid"),
        ("RoutePins", "supporting", "grid"),
        ("TollWindows", "supporting", "grid"),
        ("YenKShortest", "supporting", "grid"),
        ("DoorCuts", "supporting", "grid"),
        ("TurnBudget", "supporting", "grid"),
        ("BackupRoutes", "supporting", "grid"),
        ("CanonicalAStarField", "supporting", "grid"),
        ("LoadSplit", "supporting", "grid"),
        ("RepairableAStarField", "supporting", "grid"),
        ("DoorVisits", "supporting", "grid"),
        ("ShortestPathCount", "supporting", "grid"),
        ("FareMenu", "supporting", "grid"),
        ("AllOptimalPaths", "supporting", "grid"),
        ("RouteClasses", "supporting", "grid"),
        ("TwoStepDetours", "supporting", "grid"),
        ("MapfTargetAssignment", "supporting", "grid"),
        ("BayDelays", "supporting", "grid"),
        ("DepartureWindows", "supporting", "grid"),
        ("shortcut_waypoints", "supporting", "any-angle-grid"),
        ("reroute_after_closure", "supporting", "grid"),
        ("RouteEdit", "supporting", "grid"),
        ("TerrainSkeleton", "supporting", "grid"),
        ("Polyanya", "primary", "exact-navmesh"),
        ("PolyanyaBuilder", "supporting", "prepared-navmesh"),
        ("TRAStarBuilder", "supporting", "prepared-navmesh"),
    ] {
        let row = rows
            .iter()
            .find(|row| row.surface_name == name)
            .expect("solver row");
        assert_eq!(row.role, role);
        assert_eq!(row.domain, domain);
    }

    let recommendation = rows
        .iter()
        .find(|row| row.surface_name == "SolverPortfolio::recommend")
        .expect("recommendation row");
    assert_eq!(recommendation.category, "recommendation");
    assert_eq!(
        recommendation.example_command.as_deref(),
        Some("cargo run --example solver_selection")
    );

    let discovery = rows
        .iter()
        .find(|row| {
            row.surface_name
                == "condor_bench::consumer_surface_index::ConsumerSurfaceIndex::catalog"
        })
        .expect("consumer surface index row");
    assert_eq!(discovery.category, "discovery");
    assert_eq!(
        discovery.evidence_id.as_deref(),
        Some("catalog:consumer-surface-index-v0")
    );
}
