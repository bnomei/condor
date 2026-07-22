use condor_grid::{Grid, MapfAgent, MapfObjective, MapfProblem, MapfStarterPlanner, Point};

#[path = "mapf_conformance/foundation.rs"]
mod foundation;
#[path = "mapf_conformance/starter_planner.rs"]
mod starter_planner;

#[test]
fn starter_planner_builds_a_bounded_single_agent_plan() {
    let problem = MapfProblem {
        problem_id: "direct-owner-smoke".to_string(),
        grid: Grid::new(3, 1).expect("small grid is valid"),
        agents: vec![MapfAgent::new("alpha", Point::new(0, 0), Point::new(2, 0))],
        objective: MapfObjective::SumOfCosts,
    };

    let result = MapfStarterPlanner::new(2).plan(&problem);

    assert!(result.is_solved());
    assert!(
        result
            .validation_report()
            .is_some_and(|report| report.valid)
    );
}
