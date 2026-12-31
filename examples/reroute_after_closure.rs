//! After a tile closes, meet the deadline with the fewest changed courier paths.

use condor::{
    Grid, MapfAgent, MapfAgentPath, MapfObjective, MapfPlan, MapfProblem, Point,
    reroute_after_closure,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Number the two open rows 0123 / 4567. Short tracks wait at the goal.
    let p = |i: usize| Point::new(i % 4, i / 4);
    let mut problem = MapfProblem {
        problem_id: "dispatch".into(),
        grid: Grid::new(4, 2)?,
        agents: vec![
            MapfAgent::new("Zoe", p(0), p(5)),
            MapfAgent::new("Ari", p(2), p(1)),
            MapfAgent::new("Kai", p(3), p(2)),
        ],
        objective: MapfObjective::Makespan,
    };
    let issued = MapfPlan::new(vec![
        MapfAgentPath::new("Kai", vec![p(3), p(2)]),
        MapfAgentPath::new("Zoe", vec![p(0), p(4), p(5)]),
        MapfAgentPath::new("Ari", vec![p(2), p(1)]),
    ]);
    let repair = reroute_after_closure(&problem, &issued, 2, p(4))?.expect("detour via 1");
    assert_eq!(repair.changed_ids, ["Zoe", "Ari", "Kai"]);
    println!(
        "Close 4: only Zoe used it. Notify {:?}.",
        repair.changed_ids
    );
    for tick in 0..=2 {
        print!("Tick {tick}:");
        for path in &repair.plan.agent_paths {
            let cell = path.positions[tick];
            print!(" {} at {}", path.agent_id, cell.y * 4 + cell.x);
        }
        println!();
    }

    // Each closure is independent and uses the originally issued plan.
    let quiet = reroute_after_closure(&problem, &issued, 2, p(7))?.expect("old tracks still work");
    assert!(quiet.changed_ids.is_empty());
    println!("Close 7 instead: keep all orders.");

    // A different dispatch needs both ticks just to cross the top row.
    problem.agents = vec![MapfAgent::new("Zoe", p(0), p(2))];
    let straight = MapfPlan::new(vec![MapfAgentPath::new("Zoe", vec![p(0), p(1), p(2)])]);
    assert!(reroute_after_closure(&problem, &straight, 2, p(1))?.is_none());
    println!("Solo trip 0 to 2, close 1: impossible by tick 2.");
    Ok(())
}
