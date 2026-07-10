use condor::{
    Cell, Grid, MapfAgent, MapfAgentPath, MapfConflict, MapfObjective, MapfPlan, MapfProblem,
    Point, load_mapf_fixture_pack,
};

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

#[test]
fn waits_are_legal_and_trailing_goal_waits_do_not_increase_cost() {
    let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
    grid.set_cell(Point::new(1, 0), Cell::Open)
        .expect("cell should be in bounds");
    let problem = MapfProblem {
        problem_id: "waits".to_string(),
        grid,
        agents: vec![MapfAgent::new("alpha", Point::new(0, 0), Point::new(2, 0))],
        objective: MapfObjective::SumOfCosts,
    };
    let plan = MapfPlan::new(vec![MapfAgentPath::new(
        "alpha",
        vec![
            Point::new(0, 0),
            Point::new(0, 0),
            Point::new(1, 0),
            Point::new(2, 0),
            Point::new(2, 0),
            Point::new(2, 0),
        ],
    )]);

    let report = problem.validate_plan(&plan);

    assert!(report.valid);
    assert_eq!(report.metrics.makespan, 3);
    assert_eq!(report.metrics.sum_of_costs, 3);
}

#[test]
fn validator_reports_goal_not_reached() {
    let problem = single_agent_problem("goal-not-reached");
    let plan = MapfPlan::new(vec![MapfAgentPath::new(
        "alpha",
        vec![Point::new(0, 0), Point::new(1, 0)],
    )]);

    let report = problem.validate_plan(&plan);

    assert!(!report.valid);
    assert!(
        report.conflicts.iter().any(|conflict| matches!(
            conflict,
            MapfConflict::GoalNotReached {
                agent_id,
                expected,
                actual
            } if agent_id == "alpha"
                && *expected == Point::new(2, 0)
                && *actual == Point::new(1, 0)
        )),
        "goal-not-reached should be reported: {:?}",
        report.conflicts
    );
}

#[test]
fn validator_reports_goal_departure_after_first_arrival() {
    let problem = single_agent_problem("goal-departed");
    let plan = MapfPlan::new(vec![MapfAgentPath::new(
        "alpha",
        vec![
            Point::new(0, 0),
            Point::new(1, 0),
            Point::new(2, 0),
            Point::new(1, 0),
        ],
    )]);

    let report = problem.validate_plan(&plan);

    assert!(!report.valid);
    assert_eq!(report.metrics.sum_of_costs, 2);
    assert!(
        report.conflicts.iter().any(|conflict| matches!(
            conflict,
            MapfConflict::GoalDeparted {
                agent_id,
                timestep: 3,
                goal,
                actual
            } if agent_id == "alpha"
                && *goal == Point::new(2, 0)
                && *actual == Point::new(1, 0)
        )),
        "goal-departed should be reported: {:?}",
        report.conflicts
    );
}

#[test]
fn validator_treats_missing_trailing_waits_as_held_goal_occupancy() {
    let problem = MapfProblem {
        problem_id: "held-goal-occupancy".to_string(),
        grid: Grid::new(3, 1).expect("grid dimensions are valid"),
        agents: vec![
            MapfAgent::new("alpha", Point::new(0, 0), Point::new(1, 0)),
            MapfAgent::new("bravo", Point::new(2, 0), Point::new(1, 0)),
        ],
        objective: MapfObjective::SumOfCosts,
    };
    let plan = MapfPlan::new(vec![
        MapfAgentPath::new("alpha", vec![Point::new(0, 0), Point::new(1, 0)]),
        MapfAgentPath::new(
            "bravo",
            vec![Point::new(2, 0), Point::new(2, 0), Point::new(1, 0)],
        ),
    ]);

    let report = problem.validate_plan(&plan);

    assert!(!report.valid);
    assert!(
        report.conflicts.iter().any(|conflict| matches!(
            conflict,
            MapfConflict::Vertex {
                timestep: 2,
                point,
                agent_ids,
            } if *point == Point::new(1, 0)
                && agent_ids == &vec!["alpha".to_string(), "bravo".to_string()]
        )),
        "held goal occupancy should be reported: {:?}",
        report.conflicts
    );
}

fn single_agent_problem(problem_id: &str) -> MapfProblem {
    MapfProblem {
        problem_id: problem_id.to_string(),
        grid: Grid::new(3, 1).expect("grid dimensions are valid"),
        agents: vec![MapfAgent::new("alpha", Point::new(0, 0), Point::new(2, 0))],
        objective: MapfObjective::SumOfCosts,
    }
}
