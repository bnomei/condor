//! Two couriers in a two-cell aisle cannot swap places. Can either use either bay?

use condor::{
    Grid, MapfAgent, MapfObjective, MapfProblem, MapfStarterPlanner, MapfTargetAssignment, Point,
};

fn main() {
    let starts = [Point::new(0, 0), Point::new(1, 0)];
    let bays = [starts[1], starts[0]];
    let named = MapfProblem {
        problem_id: "two-cell swap".into(),
        grid: Grid::new(2, 1).unwrap(),
        agents: vec![
            MapfAgent::new("alpha", starts[0], bays[0]),
            MapfAgent::new("bravo", starts[1], bays[1]),
        ],
        objective: MapfObjective::SumOfCosts,
    };
    let starter = MapfStarterPlanner::new(2);
    assert!(!starter.plan(&named).is_solved());
    println!("Named swap: no room to pass.");

    // The dispatcher allows a different order. Matching alone supplies no walks.
    let assignment = MapfTargetAssignment
        .assign(&named.grid, &starts, &bays)
        .unwrap();
    assert_eq!(assignment.goal_of, [1, 0]);
    let mut flexible = named.clone();
    for (agent, &bay) in flexible.agents.iter_mut().zip(&assignment.goal_of) {
        agent.goal = bays[bay];
    }
    let result = starter.plan(&flexible);
    let report = flexible.validate_plan(result.solved_plan().unwrap());
    assert!(report.valid);
    assert_eq!(report.metrics.sum_of_costs, 0);
    println!(
        "Interchangeable bays: {:?}, hop bound {}, validated arrival sum {}.",
        assignment.goal_of, assignment.total_distance, report.metrics.sum_of_costs
    );
}
