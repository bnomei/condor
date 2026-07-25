//! MAPF **conformance** against the harness starter fixture pack.
//!
//! Validates multi-agent plan validity, conflict models, and the starter planner
//! slice on `fixtures/grid/mapf-conformance.toml`. Not a community MAPF benchmark
//! suite and not a capture/scorecard lane.

#[path = "mapf_conformance/starter_planner.rs"]
mod starter_planner;

use condor::{MapfConflict, Point};
use condor_harness::mapf::load_mapf_fixture_pack;

fn fixture_report(fixture_id: &str) -> condor::MapfValidationReport {
    let pack = load_mapf_fixture_pack().expect("MAPF fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| fixture.fixture_id == fixture_id)
        .unwrap_or_else(|| panic!("missing MAPF fixture {fixture_id}"));
    fixture.problem.validate_plan(&fixture.plan)
}

#[test]
fn mapf_fixture_pack_matches_declared_expectations() {
    let pack = load_mapf_fixture_pack().expect("MAPF fixture pack should load");

    assert_eq!(pack.format_version, 1);
    assert!(pack.fixtures.len() >= 5);
    assert!(
        pack.fixtures.iter().any(|fixture| {
            fixture.fixture_id == "starter-wait-required" && fixture.slice == "planner"
        }),
        "fixture pack should include a planner-owned wait-required case"
    );

    for fixture in &pack.fixtures {
        assert!(
            matches!(fixture.slice.as_str(), "foundation" | "planner"),
            "{} should use a documented fixture slice",
            fixture.fixture_id
        );
        let report = fixture.problem.validate_plan(&fixture.plan);
        assert_eq!(
            report.valid, fixture.expected_valid,
            "{} validity should match its manifest expectation: {:?}",
            fixture.fixture_id, report.conflicts
        );
    }
}

#[test]
fn wait_required_fixture_reports_fixed_objective_metrics() {
    let report = fixture_report("starter-wait-required");

    assert!(report.valid);
    assert!(report.conflicts.is_empty());
    assert_eq!(report.metrics.makespan, 2);
    assert_eq!(report.metrics.sum_of_costs, 4);
}

#[test]
fn conflict_free_fixture_reports_fixed_objective_metrics() {
    let report = fixture_report("starter-conflict-free-corridor");

    assert!(report.valid);
    assert!(report.conflicts.is_empty());
    assert_eq!(report.metrics.makespan, 4);
    assert_eq!(report.metrics.sum_of_costs, 8);
}

#[test]
fn validator_reports_vertex_conflicts() {
    let report = fixture_report("starter-vertex-conflict");

    assert!(!report.valid);
    assert!(
        report.conflicts.iter().any(|conflict| matches!(
            conflict,
            MapfConflict::Vertex {
                timestep: 1,
                point,
                agent_ids
            } if *point == Point::new(1, 1)
                && agent_ids == &vec!["alpha".to_string(), "bravo".to_string()]
        )),
        "vertex conflict should be reported: {:?}",
        report.conflicts
    );
}

#[test]
fn validator_reports_edge_swap_conflicts() {
    let report = fixture_report("starter-edge-swap-conflict");

    assert!(!report.valid);
    assert!(
        report
            .conflicts
            .iter()
            .any(|conflict| matches!(conflict, MapfConflict::EdgeSwap { timestep: 1, .. })),
        "edge-swap conflict should be reported: {:?}",
        report.conflicts
    );
}

#[test]
fn validator_reports_blocked_cells_and_illegal_transitions() {
    let report = fixture_report("starter-invalid-move");

    assert!(!report.valid);
    assert!(
        report
            .conflicts
            .iter()
            .any(|conflict| matches!(conflict, MapfConflict::BlockedCell { .. })),
        "blocked cell should be reported: {:?}",
        report.conflicts
    );
    assert!(
        report
            .conflicts
            .iter()
            .any(|conflict| matches!(conflict, MapfConflict::IllegalTransition { .. })),
        "illegal transition should be reported: {:?}",
        report.conflicts
    );
}

#[test]
fn validator_reports_invalid_starts_and_goals() {
    let report = fixture_report("starter-invalid-start-goal");

    assert!(!report.valid);
    assert!(
        report
            .conflicts
            .iter()
            .any(|conflict| matches!(conflict, MapfConflict::InvalidStart { .. })),
        "invalid start should be reported: {:?}",
        report.conflicts
    );
    assert!(
        report
            .conflicts
            .iter()
            .any(|conflict| matches!(conflict, MapfConflict::InvalidGoal { .. })),
        "invalid goal should be reported: {:?}",
        report.conflicts
    );
}
