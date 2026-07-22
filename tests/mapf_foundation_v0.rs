use condor::{
    Cell, Grid, MapfAgent, MapfAgentPath, MapfConflict, MapfObjective, MapfPlan, MapfProblem, Point,
};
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
