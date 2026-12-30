//! Fixture-free direct MAPF planning and dispatch contracts.

use condor_grid::{
    BayDelayError, BayDelays, Grid, MapfAgent, MapfObjective, MapfProblem, MapfStarterPlanner,
    MapfTargetAssignment, Point, TargetAssignmentError,
};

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

#[test]
fn permitted_reassignment_reduces_validated_arrival_sum() {
    let starts = [Point::new(0, 0), Point::new(4, 1)];
    let goals = [Point::new(3, 0), Point::new(1, 1)];
    let grid = Grid::new(5, 2).unwrap();
    let assignment = MapfTargetAssignment.assign(&grid, &starts, &goals).unwrap();
    let starter = MapfStarterPlanner::new(3);
    let arrival_sum = |pairing: &[usize]| {
        let problem = MapfProblem {
            problem_id: "two lanes".into(),
            grid: grid.clone(),
            agents: vec![
                MapfAgent::new("a", starts[0], goals[pairing[0]]),
                MapfAgent::new("b", starts[1], goals[pairing[1]]),
            ],
            objective: MapfObjective::SumOfCosts,
        };
        let result = starter.plan(&problem);
        let report = problem.validate_plan(result.solved_plan().unwrap());
        assert!(report.valid);
        report.metrics.sum_of_costs
    };
    assert_eq!(arrival_sum(&[0, 1]), 6);
    assert_eq!(assignment.total_distance, 4);
    assert_eq!(arrival_sum(&assignment.goal_of), 4);
}

#[test]
fn matching_counts_hops_and_distinct_entries_even_for_repeated_cells() {
    let grid = Grid::try_from_rows([".9..", "...."]).unwrap();
    let start = Point::new(0, 0);
    let expensive = Point::new(1, 0);
    let goals = [expensive, Point::new(1, 1), expensive];
    let mut answer = MapfTargetAssignment
        .assign(&grid, &[start; 2], &goals)
        .unwrap();
    answer.goal_of.sort_unstable();
    assert_eq!(answer.goal_of, [0, 2]);
    assert_eq!(answer.total_distance, 2);
    assert!(
        MapfTargetAssignment
            .assign(&grid, &[], &goals)
            .unwrap()
            .goal_of
            .is_empty()
    );
}

#[test]
fn matching_rejects_oversized_products_after_endpoint_checks() {
    let grid = Grid::new(1, 1).unwrap();
    let mut points = vec![Point::new(0, 0); 65536];
    // Even a tiny map can have enough repeated entries to wrap a 32-bit product.
    assert_eq!(
        MapfTargetAssignment.assign(&grid, &points, &points),
        Err(TargetAssignmentError::Limit)
    );
    let invalid = Point::new(1, 0);
    points[0] = invalid;
    for starts in [&points[..], &[]] {
        assert_eq!(
            MapfTargetAssignment.assign(&grid, starts, &points),
            Err(TargetAssignmentError::InvalidEndpoint { point: invalid })
        );
    }
    assert_eq!(
        MapfTargetAssignment.assign(&grid, &points, &[]),
        Err(TargetAssignmentError::NotEnoughGoals {
            agents: 65536,
            goals: 0
        })
    );
}

#[test]
fn dates_charge_the_final_occupant_and_can_be_retried() {
    let grid = Grid::new(4, 1).unwrap();
    let [a, b, c, d] = [0, 1, 2, 3].map(|x| Point::new(x, 0));
    let starts = [b, a];
    let bays = [d, b];
    let shift = BayDelays::prepare(&grid, &starts, &bays, 3).unwrap();
    assert_eq!(shift.minimum_moves(), 3);
    assert_eq!(shift.rescue(&[0]), Err(BayDelayError::Invalid));
    assert_eq!(shift.rescue(&[0, 0]), Ok(None));
    let answer = shift.rescue(&[2, 0]).unwrap().unwrap();
    assert_eq!(answer.delayed, [1]);
    assert_eq!(answer.moves, 3);
    let rows = answer.plan.agent_paths;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].agent_id, "0");
    assert_eq!(rows[0].positions, [b, c, d, d]);
    assert_eq!(rows[1].agent_id, "1");
    assert_eq!(rows[1].positions, [a, b, b, b]);
    assert!(
        shift
            .rescue(&[usize::MAX, 1])
            .unwrap()
            .unwrap()
            .delayed
            .is_empty()
    );
}
