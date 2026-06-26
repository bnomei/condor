use condor::{
    Grid, MapfAgent, MapfObjective, MapfProblem, MapfStarterPlanner, MapfStarterPlannerFailure,
    MapfStarterPlannerOutcome, Point, load_mapf_fixture_pack,
};

fn wait_required_problem() -> MapfProblem {
    load_mapf_fixture_pack()
        .expect("MAPF fixture pack should load")
        .fixtures
        .into_iter()
        .find(|fixture| fixture.fixture_id == "starter-wait-required")
        .expect("starter wait-required fixture should exist")
        .problem
}

#[test]
fn starter_planner_solves_wait_required_fixture() {
    let problem = wait_required_problem();
    let result = MapfStarterPlanner::new(5).plan(&problem);

    assert!(result.is_solved());
    let validation = result
        .validation_report()
        .expect("solved results carry validation");
    assert!(validation.valid);
    assert!(validation.conflicts.is_empty());

    assert!(result.partial_plan().is_none());
    let plan = result
        .solved_plan()
        .expect("solved result carries a solved plan");
    assert_eq!(result.plan(), Some(plan));
    let bravo = plan
        .agent_paths
        .iter()
        .find(|path| path.agent_id == "bravo")
        .expect("bravo path should be present");
    assert_eq!(
        &bravo.positions[..3],
        &[Point::new(1, 1), Point::new(1, 1), Point::new(1, 0)]
    );
}

#[test]
fn starter_planner_reports_explicit_bounded_failure() {
    let problem = MapfProblem {
        problem_id: "starter-bounded-failure".to_string(),
        grid: Grid::new(3, 1).expect("grid dimensions are valid"),
        agents: vec![MapfAgent::new("alpha", Point::new(0, 0), Point::new(2, 0))],
        objective: MapfObjective::SumOfCosts,
    };

    let result = MapfStarterPlanner::new(1).plan(&problem);

    assert!(!result.is_solved());
    assert!(result.solved_plan().is_none());
    assert!(
        result
            .partial_plan()
            .expect("failed result carries partial plan")
            .agent_paths
            .is_empty()
    );
    match result.outcome {
        MapfStarterPlannerOutcome::Failed {
            reason:
                MapfStarterPlannerFailure::NoPathWithinHorizon {
                    agent_id,
                    max_timesteps,
                },
            partial_plan,
        } => {
            assert_eq!(agent_id, "alpha");
            assert_eq!(max_timesteps, 1);
            assert!(partial_plan.agent_paths.is_empty());
        }
        other => panic!("expected bounded no-path failure, got {other:?}"),
    }
}

#[test]
fn starter_planner_revalidates_before_reporting_solved() {
    let problem = wait_required_problem();
    let result = MapfStarterPlanner::new(5).plan(&problem);

    match &result.outcome {
        MapfStarterPlannerOutcome::Solved { plan, validation } => {
            assert_eq!(validation, &problem.validate_plan(plan));
            assert!(validation.valid);
            assert!(validation.conflicts.is_empty());
            assert_eq!(result.solved_plan(), Some(plan));
            assert!(result.partial_plan().is_none());
        }
        other => panic!("expected solved result, got {other:?}"),
    }
}

#[test]
fn starter_planner_reports_invalid_start_for_blocked_start_cell() {
    let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
    assert!(grid.set_cell(Point::new(0, 0), condor::Cell::Blocked));

    let problem = MapfProblem {
        problem_id: "starter-invalid-start".to_string(),
        grid,
        agents: vec![MapfAgent::new("alpha", Point::new(0, 0), Point::new(2, 0))],
        objective: MapfObjective::SumOfCosts,
    };

    let result = MapfStarterPlanner::new(64).plan(&problem);

    assert!(!result.is_solved());
    match result.outcome {
        MapfStarterPlannerOutcome::Failed {
            reason: MapfStarterPlannerFailure::InvalidStart { agent_id, point },
            ..
        } => {
            assert_eq!(agent_id, "alpha");
            assert_eq!(point, Point::new(0, 0));
        }
        other => panic!("expected invalid-start failure, got {other:?}"),
    }
}

#[test]
fn starter_planner_reports_invalid_goal_for_blocked_goal_cell() {
    let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
    assert!(grid.set_cell(Point::new(2, 0), condor::Cell::Blocked));

    let problem = MapfProblem {
        problem_id: "starter-invalid-goal".to_string(),
        grid,
        agents: vec![MapfAgent::new("alpha", Point::new(0, 0), Point::new(2, 0))],
        objective: MapfObjective::SumOfCosts,
    };

    let result = MapfStarterPlanner::new(64).plan(&problem);

    assert!(!result.is_solved());
    match result.outcome {
        MapfStarterPlannerOutcome::Failed {
            reason: MapfStarterPlannerFailure::InvalidGoal { agent_id, point },
            ..
        } => {
            assert_eq!(agent_id, "alpha");
            assert_eq!(point, Point::new(2, 0));
        }
        other => panic!("expected invalid-goal failure, got {other:?}"),
    }
}

#[test]
fn starter_planner_saturates_unbounded_horizon() {
    // A near-`usize::MAX` horizon must be clamped to MAX_TIMESTEPS so goal
    // acceptance, reservation, and padding stay bounded instead of iterating
    // ~2^64 reservation checks or overflowing `max_timesteps + 1`.
    let planner = MapfStarterPlanner::new(usize::MAX);
    assert_eq!(planner.max_timesteps(), MapfStarterPlanner::MAX_TIMESTEPS);

    let problem = MapfProblem {
        problem_id: "starter-unbounded-horizon".to_string(),
        grid: Grid::new(5, 5).expect("grid dimensions are valid"),
        agents: vec![MapfAgent::new("alpha", Point::new(0, 0), Point::new(4, 4))],
        objective: MapfObjective::SumOfCosts,
    };

    // Completes promptly (no hang / OOM) and produces a valid plan.
    let result = planner.plan(&problem);
    assert!(result.is_solved());
}
