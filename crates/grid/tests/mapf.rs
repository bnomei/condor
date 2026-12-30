//! Fixture-free direct MAPF planning and dispatch contracts.

use condor_grid::{
    BayDelayError, BayDelays, DepartureError, DepartureWindows, Grid, MapfAgent, MapfAgentPath,
    MapfObjective, MapfPlan, MapfProblem, MapfStarterPlanner, MapfTargetAssignment, Point,
    TargetAssignmentError, reroute_after_closure,
};

#[test]
fn rerouting_prefers_four_edits_on_two_couriers_to_three_edits_on_three() {
    // Open rows 012 / 345. Close 5. The alternative 0301 / 1012 / 2143
    // changes just one position each but needs three notifications.
    let p = |i: usize| Point::new(i % 3, i / 3);
    let mut problem = MapfProblem {
        problem_id: "notifications".into(),
        grid: Grid::try_from_rows(["...", "9.."]).unwrap(),
        agents: vec![
            MapfAgent::new("Zoe", p(0), p(1)),
            MapfAgent::new("Kai", p(1), p(2)),
            MapfAgent::new("Ari", p(2), p(3)),
        ],
        objective: MapfObjective::SumOfCosts,
    };
    let track = |name: &str, cells: [usize; 4]| MapfAgentPath::new(name, cells.map(p).to_vec());
    let issued = MapfPlan::new(vec![
        track("Ari", [2, 5, 4, 3]),
        track("Kai", [1, 4, 1, 2]),
        track("Zoe", [0, 0, 0, 1]),
    ]);
    let repair = reroute_after_closure(&problem, &issued, 3, p(5))
        .unwrap()
        .unwrap();
    assert_eq!(repair.changed_ids, ["Zoe", "Ari"]);
    assert_eq!(
        repair.plan.agent_paths,
        [
            track("Zoe", [0, 3, 4, 1]),
            track("Kai", [1, 4, 1, 2]),
            track("Ari", [2, 1, 0, 3]),
        ]
    );
    problem
        .grid
        .set_cell(p(5), condor_grid::Cell::Blocked)
        .unwrap();
    assert!(problem.validate_plan(&repair.plan).valid);
}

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
fn departures_distinguish_swapping_from_following_with_identical_occupied_cells() {
    let grid = Grid::try_from_rows(["9.", ".."]).unwrap();
    let [a, b, c, d] = [
        Point::new(0, 0),
        Point::new(1, 0),
        Point::new(0, 1),
        Point::new(1, 1),
    ];
    let prepare = |left, right| {
        // IDs are labels, even if repeated. Only the directed moves change.
        let fixed = [
            MapfAgentPath::new("van", vec![a, left]),
            MapfAgentPath::new("van", vec![d, right]),
        ];
        DepartureWindows::prepare(&grid, &fixed, b, a, 1).unwrap()
    };
    let swap = prepare(b, c);
    assert_eq!(swap.ranges().len(), 0);
    assert_eq!(swap.path(0), Ok(None));
    let follow = prepare(c, b);
    assert_eq!(follow.path(0), Ok(Some(vec![b, a])));
    assert_eq!(follow.arrival(0), Ok(Some(1)));
    assert_eq!(follow.path(1), Ok(None));
    assert_eq!(follow.path(usize::MAX), Err(DepartureError::Horizon));
}

#[test]
fn departures_validate_traffic_even_when_the_goal_is_held() {
    let grid = Grid::new(3, 1).unwrap();
    let [a, b, c] = [0, 1, 2].map(|x| Point::new(x, 0));
    let prepare = |first, second| {
        let fixed = [
            MapfAgentPath::new("one", first),
            MapfAgentPath::new("two", second),
        ];
        DepartureWindows::prepare(&grid, &fixed, c, a, 2)
    };
    for (first, second) in [
        (vec![a], vec![]),
        (vec![a], vec![b, c, b]), // left its final cell
        (vec![a], vec![c, a]),    // jumped
        (vec![a], vec![c, b, a]), // collided with the implicit hold
        (vec![b, a], vec![a, b]), // swapped
        (vec![a], vec![Point::new(usize::MAX, 0)]),
    ] {
        assert_eq!(prepare(first, second).unwrap_err(), DepartureError::Invalid);
    }
    assert_eq!(
        prepare(vec![a], vec![b; 4]).unwrap_err(),
        DepartureError::Horizon
    );
    assert_eq!(prepare(vec![a], vec![b]).unwrap().ranges().len(), 0);
}

#[test]
fn rebuilding_after_an_edit_can_change_the_path_at_every_unchanged_arrival() {
    let grid = Grid::try_from_rows(["...", ".#.", "..."]).unwrap();
    let prepare = |y| {
        let van = MapfAgentPath::new("van", vec![Point::new(1, y)]);
        DepartureWindows::prepare(&grid, &[van], Point::new(0, 1), Point::new(2, 1), 6).unwrap()
    };
    let before = prepare(2);
    let after = prepare(0);
    assert!(before.ranges().eq(after.ranges()));
    for t in 0..=2 {
        assert_eq!(before.path(t).unwrap().unwrap()[2], Point::new(1, 0));
        assert_eq!(after.path(t).unwrap().unwrap()[2], Point::new(1, 2));
    }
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
