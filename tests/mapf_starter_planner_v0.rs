use condor::{
    Grid, MapfAgent, MapfObjective, MapfProblem, Point,
    mapf::{MapfStarterPlanner, MapfStarterPlannerFailure, MapfStarterPlannerOutcome},
};

fn wait_required_problem() -> MapfProblem {
    MapfProblem {
        problem_id: "starter-wait-required".to_string(),
        grid: Grid::new(3, 2).expect("grid dimensions are valid"),
        agents: vec![
            MapfAgent::new("alpha", Point::new(0, 0), Point::new(2, 0)),
            MapfAgent::new("bravo", Point::new(1, 1), Point::new(1, 0)),
        ],
        objective: MapfObjective::SumOfCosts,
    }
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

    let plan = result.plan().expect("solved result carries a plan");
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
        }
        other => panic!("expected solved result, got {other:?}"),
    }
}
