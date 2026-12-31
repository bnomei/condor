use super::*;
use crate::{MapfAgent, MapfObjective};

fn issue(grid: Grid, rows: &[&[usize]]) -> (MapfProblem, MapfPlan) {
    let mut agents = Vec::new();
    let mut paths = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let path: Vec<_> = row.iter().map(|&c| grid.point_from_index(c)).collect();
        let name = format!("rider-{i}");
        agents.push(MapfAgent::new(&name, path[0], *path.last().unwrap()));
        paths.push(MapfAgentPath::new(name, path));
    }
    let problem = MapfProblem {
        grid,
        agents,
        objective: MapfObjective::Makespan,
        problem_id: "depot".into(),
    };
    let plan = MapfPlan::new(paths);
    assert!(problem.validate_plan(&plan).valid);
    (problem, plan)
}

fn corner() -> (MapfProblem, MapfPlan) {
    issue(
        Grid::new(3, 3).unwrap(),
        &[&[0, 3, 4, 4], &[1, 0, 3, 3], &[2, 5, 8, 7]],
    )
}

fn line(n: usize) -> (MapfProblem, MapfPlan) {
    let w = n + 1;
    let mut rows = vec![[0, w, w + 1]];
    rows.extend((1..n).map(|i| [i + 1, i, i]));
    issue(
        Grid::new(w, 2).unwrap(),
        &rows.iter().map(|p| p.as_slice()).collect::<Vec<_>>(),
    )
}

#[test]
fn more_time_can_save_a_couriers_orders() {
    let (mut problem, mut plan) = corner();
    plan.agent_paths.reverse();
    let closed = Point::new(2, 2);
    for (h, first_changed) in [(3, 0), (4, 0), (5, 1)] {
        let repair = reroute_after_closure(&problem, &plan, h, closed)
            .unwrap()
            .unwrap();
        assert_eq!(
            repair.changed_ids,
            ["rider-0", "rider-1", "rider-2"][first_changed..]
        );
        assert!(
            repair
                .plan
                .agent_paths
                .iter()
                .all(|row| row.positions.len() == h + 1)
        );
        problem.grid.set_cell(closed, crate::Cell::Blocked).unwrap();
        assert!(problem.validate_plan(&repair.plan).valid);
        problem.grid.set_cell(closed, crate::Cell::Open).unwrap();
    }
}

#[test]
fn one_collision_can_reach_every_follower_in_two_ticks() {
    for n in [1, 3, 8, 64] {
        let (problem, plan) = line(n);
        let repair = reroute_after_closure(&problem, &plan, 2, Point::new(0, 1))
            .unwrap()
            .unwrap();
        assert_eq!(repair.changed_ids.len(), n);
        for (i, row) in repair.plan.agent_paths.iter().enumerate().skip(1) {
            assert_eq!(
                row.positions,
                [Point::new(i + 1, 0), Point::new(i + 1, 0), Point::new(i, 0)]
            );
        }
    }
}

#[test]
fn a_longer_deadline_can_exhaust_the_conflict_depth() {
    // Rider 1 parks on the only remaining exit. Every tick that rider 0
    // can delay leaving produces another conflict before both orders change.
    let (mut problem, plan) = line(2);
    let closed = Point::new(0, 1);
    assert_eq!(
        reroute_after_closure(&problem, &plan, 65, closed),
        Err(RerouteError::Limit)
    );
    let repair = reroute_after_closure(&problem, &plan, 64, closed)
        .unwrap()
        .unwrap();
    assert_eq!(repair.changed_ids, ["rider-0", "rider-1"]);
    problem.grid.set_cell(closed, crate::Cell::Blocked).unwrap();
    assert!(problem.validate_plan(&repair.plan).valid);
}

#[test]
fn even_an_unused_closure_requires_valid_named_orders() {
    let (mut problem, mut plan) = issue(Grid::new(3, 2).unwrap(), &[&[0, 1], &[2, 5]]);
    let closed = Point::new(0, 1);
    let invalid = |problem: &MapfProblem, issued: &MapfPlan| {
        assert_eq!(
            reroute_after_closure(problem, issued, 3, closed),
            Err(RerouteError::Invalid)
        );
    };
    let [a, b, c, e, f] = [0, 1, 2, 4, 5].map(|i| problem.grid.point_from_index(i));
    for positions in [
        vec![],
        vec![b],
        vec![a, a],
        vec![a, e, b],    // diagonal
        vec![a, b, a, b], // left the goal
        vec![a, Point::new(usize::MAX, usize::MAX), b],
    ] {
        plan.agent_paths[0].positions = positions;
        invalid(&problem, &plan);
    }
    plan.agent_paths[0].positions = vec![a, b];
    plan.agent_paths[1].positions = vec![c, c, b, e];
    problem.agents[1].goal = e;
    invalid(&problem, &plan); // crossed an implicit hold
    plan.agent_paths[1].positions = vec![b, a];
    problem.agents[1] = MapfAgent::new("rider-1", b, a);
    invalid(&problem, &plan); // swapped
    plan.agent_paths[1] = MapfAgentPath::new("rider-0", vec![c, f]);
    problem.agents[1] = MapfAgent::new("rider-1", c, f);
    invalid(&problem, &plan); // duplicate path ID
    problem.agents[1].agent_id = "rider-0".into();
    invalid(&problem, &plan); // duplicate agent ID in the problem
}

#[test]
fn slot_limit_includes_walls_and_tick_zero() {
    let (mut problem, plan) = issue(Grid::new(4096, 1).unwrap(), &[&[0]]);
    // 4080 open cells would fit even at 257 ticks, but the full grid does not.
    for x in 4080..4096 {
        problem
            .grid
            .set_cell(Point::new(x, 0), crate::Cell::Blocked)
            .unwrap();
    }
    let closed = Point::new(1, 0);
    assert_eq!(
        reroute_after_closure(&problem, &plan, 256, closed),
        Err(RerouteError::Limit)
    );
    let quiet = reroute_after_closure(&problem, &plan, 255, closed)
        .unwrap()
        .unwrap();
    assert_eq!(
        quiet.plan.agent_paths[0].positions,
        vec![Point::new(0, 0); 256]
    );
}

#[test]
fn unchanged_impossible_invalid_and_declined_are_distinct() {
    let (problem, plan) = issue(Grid::new(3, 2).unwrap(), &[&[0, 1, 2], &[5]]);
    let quiet = reroute_after_closure(&problem, &plan, MAX_HORIZON, Point::new(1, 1))
        .unwrap()
        .unwrap();
    assert!(quiet.changed_ids.is_empty());
    assert_eq!(
        quiet.plan.agent_paths[1].positions,
        vec![Point::new(2, 1); MAX_HORIZON + 1]
    );
    let close = Point::new(1, 0);
    assert_eq!(reroute_after_closure(&problem, &plan, 2, close), Ok(None));
    assert_eq!(
        reroute_after_closure(&problem, &plan, 1, close),
        Err(RerouteError::Invalid)
    );
    assert_eq!(
        reroute_after_closure(&problem, &plan, 2, Point::new(2, 1)),
        Err(RerouteError::Invalid)
    );
    for h in [MAX_HORIZON + 1, usize::MAX] {
        assert_eq!(
            reroute_after_closure(&problem, &plan, h, close),
            Err(RerouteError::Limit)
        );
    }
    let (problem, plan) = line(65);
    assert_eq!(
        reroute_after_closure(&problem, &plan, 2, Point::new(0, 1)),
        Err(RerouteError::Limit)
    );
}
