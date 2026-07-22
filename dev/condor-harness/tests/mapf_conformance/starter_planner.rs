use condor::{MapfProblem, MapfStarterPlanner, MapfStarterPlannerOutcome, Point};
use condor_harness::mapf::load_mapf_fixture_pack;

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
