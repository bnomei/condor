//! Multi-agent goal assignment, bay deadlines, departures and rerouting.
//! `mapf-assignment` times matching and reading the selected goals, without
//! planning. `mapf-starter` times planning, validation and plan traversal;
//! all but `named` also assign goals and update the orders each iteration.

use std::hint::black_box;

use condor::{
    BayDelays, BayRescue, Grid, MapfAgent, MapfAgentPath, MapfObjective, MapfPlan, MapfProblem,
    MapfStarterPlanner, MapfTargetAssignment, Point, TargetAssignment,
};
use condor_harness::mapf::load_mapf_fixture_pack;
use criterion::Criterion;

#[path = "departures.rs"]
mod departures;
#[path = "reroute.rs"]
mod reroute;

pub(super) fn run(c: &mut Criterion) {
    departures::run(c);
    reroute::run(c);
    let pack = load_mapf_fixture_pack().unwrap();
    for (case, id, minimum) in [
        ("swap", "starter-edge-swap-conflict", 0),
        ("wait", "starter-wait-required", 3),
    ] {
        let named = &pack
            .fixtures
            .iter()
            .find(|f| f.fixture_id == id)
            .unwrap()
            .problem;
        let grid = &named.grid;
        // With two agents and no obstacles, Manhattan distances suffice to
        // score both assignments independently of scheduling conflicts.
        assert_eq!(named.agents.len(), 2);
        assert!(
            (0..grid.width())
                .all(|x| (0..grid.height()).all(|y| grid.is_walkable(Point::new(x, y))))
        );
        let starts = [0, 1].map(|i| named.agents[i].start);
        let bays = [0, 1].map(|i| named.agents[i].goal);
        let assign = || {
            MapfTargetAssignment
                .assign(black_box(grid), black_box(&starts), black_box(&bays))
                .unwrap()
        };
        let both = || {
            let (total_distance, indices) = pairings(black_box(starts), black_box(bays))
                .into_iter()
                .min()
                .unwrap();
            TargetAssignment {
                goal_of: indices.to_vec(),
                total_distance,
            }
        };
        let planner = MapfStarterPlanner::new(3);
        let result = planner.plan(named);
        if case == "swap" {
            // The unsolved fixed assignment is a control, not a timed plan.
            assert!(!result.is_solved());
        } else {
            let report = named.validate_plan(result.solved_plan().unwrap());
            assert!(report.valid);
            assert_eq!(report.metrics.sum_of_costs, 4);
            c.bench_function("mapf-starter/wait/named", |b| {
                b.iter(|| play(planner.plan(black_box(named)).solved_plan().unwrap()))
            });
            dated_pair(c, grid, starts, bays);
        }

        for (method, solve) in [
            ("assign", &assign as &dyn Fn() -> TargetAssignment),
            ("both", &both),
        ] {
            let answer = solve();
            assert_eq!(answer.total_distance, minimum);
            assert!(
                pairings(starts, bays)
                    .iter()
                    .any(|(cost, indices)| *cost == minimum && answer.goal_of == *indices)
            );
            c.bench_function(&format!("mapf-assignment/{case}/{method}"), |b| {
                b.iter(|| {
                    let answer = solve();
                    black_box(answer.total_distance);
                    for index in answer.goal_of {
                        black_box(bays[index]);
                    }
                })
            });

            // Reassignment preserves agent IDs. Cloning the problem is untimed.
            let mut order = named.clone();
            let mut dispatch = || {
                for (agent, index) in order.agents.iter_mut().zip(solve().goal_of) {
                    agent.goal = bays[index];
                }
                planner.plan(&order)
            };
            let result = dispatch();
            let report = result.validation_report().unwrap();
            assert!(report.valid && result.is_solved());
            // On the wait board, only the original pairing needs a wait.
            let waits = usize::from(case == "wait" && answer.goal_of == [0, 1]);
            assert_eq!(report.metrics.sum_of_costs, minimum + waits);
            c.bench_function(&format!("mapf-starter/{case}/{method}"), |b| {
                b.iter(|| play(dispatch().solved_plan().unwrap()))
            });
        }
    }

    // Each courier must move 15 cells east. A 240-move plan cannot change
    // rows, and no courier can park before tick 15.
    let grid = Grid::new(16, 16).unwrap();
    let starts = std::array::from_fn::<_, 16, _>(|y| Point::new(0, y));
    let bays = starts.map(|p| Point::new(15, p.y));
    let edits = [[14; 16], [15; 16], std::array::from_fn(|i| 14 + i % 2)];
    let prepare = || BayDelays::prepare(black_box(&grid), &starts, &bays, 16).unwrap();
    let shift = prepare();
    assert_eq!(shift.minimum_moves(), 240);
    for due in edits {
        let answer = shift.rescue(&due).unwrap().unwrap();
        check(&grid, &starts, &bays, 16, &due, &answer);
        assert_eq!(answer.moves, 240);
        assert!(
            answer
                .delayed
                .iter()
                .copied()
                .eq((0..16).filter(|&i| due[i] == 14))
        );
    }
    sessions(c, "bay-delays/rows", &edits, prepare, |shift, due| {
        shift.rescue(due).unwrap().unwrap()
    });
}

fn hops(a: Point, b: Point) -> usize {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}

fn pairings(starts: [Point; 2], bays: [Point; 2]) -> [(usize, [usize; 2]); 2] {
    [[0, 1], [1, 0]].map(|pair| {
        (
            hops(starts[0], bays[pair[0]]) + hops(starts[1], bays[pair[1]]),
            pair,
        )
    })
}

fn play(plan: &MapfPlan) {
    for row in &plan.agent_paths {
        black_box(&row.agent_id);
        for point in &row.positions {
            black_box(point);
        }
    }
}

// `first` includes setup and one deadline edit. Across all edits, `session`
// builds once, `reuse` skips setup, and `rebuild` builds for every edit.
// Each query returns an owned plan and visits every scheduled position.
fn sessions<T, const N: usize>(
    c: &mut Criterion,
    name: &str,
    edits: &[[usize; N]],
    build: impl Fn() -> T,
    solve: impl Fn(&T, &[usize; N]) -> BayRescue,
) {
    let query = |state: &T, due| {
        let answer = solve(state, black_box(due));
        black_box((answer.moves, &answer.delayed));
        play(&answer.plan);
    };
    c.bench_function(&format!("{name}/first"), |b| {
        b.iter(|| query(&build(), &edits[0]))
    });
    super::prepared(c, name, &build, |state| {
        for due in edits {
            query(state, due);
        }
    });
    c.bench_function(&format!("{name}/rebuild"), |b| {
        b.iter(|| {
            for due in edits {
                query(&build(), due);
            }
        })
    });
}

fn dated_pair(c: &mut Criterion, grid: &Grid, starts: [Point; 2], bays: [Point; 2]) {
    // Synthetic inclusive dates in [east, center] order. Both assignments
    // cost three, but parking at center by tick one can force a different one.
    let edits = [[1, 1], [2, 1], [2, 0], [1, 2], [1, 1]];
    let prepare = || BayDelays::prepare(black_box(grid), &starts, &bays, 3).unwrap();
    let list = || enumerate(black_box(starts), black_box(bays));
    let shift = prepare();
    let choices = list();
    assert_eq!(shift.minimum_moves(), 3);
    assert!(shift.rescue(&[0, 1]).unwrap().is_none());
    assert!(choose(&choices, &[0, 1]).is_none());
    for (due, expected) in edits.iter().zip([&[0][..], &[], &[1], &[0], &[0]]) {
        for answer in [
            shift.rescue(due).unwrap().unwrap(),
            choose(&choices, due).unwrap(),
        ] {
            check(grid, &starts, &bays, 3, due, &answer);
            assert_eq!(answer.moves, 3);
            assert_eq!(answer.delayed, expected);
        }
    }
    sessions(c, "bay-delays/wait/flow", &edits, prepare, |shift, due| {
        shift.rescue(due).unwrap().unwrap()
    });
    sessions(c, "bay-delays/wait/list", &edits, list, |choices, due| {
        choose(choices, due).unwrap()
    });
}

// The list baseline stores compatible pairs of shortest walks with waits.
// Each deadline edit scores those pairs by the number of delayed bays.
struct Choice {
    rows: [[Point; 4]; 2],
    parked: [usize; 2],
    moves: usize,
}

fn enumerate(starts: [Point; 2], bays: [Point; 2]) -> Vec<Choice> {
    fn walks(mut row: [Point; 4], tick: usize, goal: Point, out: &mut Vec<[Point; 4]>) {
        let p = row[tick];
        if hops(p, goal) > 3 - tick {
            return;
        }
        if tick == 3 {
            out.push(row);
            return;
        }
        row[tick + 1] = p;
        walks(row, tick + 1, goal, out);
        let step = |a: usize, b| if a < b { a + 1 } else { a - 1 };
        if p.x != goal.x {
            row[tick + 1] = Point::new(step(p.x, goal.x), p.y);
            walks(row, tick + 1, goal, out);
        }
        if p.y != goal.y {
            row[tick + 1] = Point::new(p.x, step(p.y, goal.y));
            walks(row, tick + 1, goal, out);
        }
    }
    let pairs = pairings(starts, bays);
    let mut choices = Vec::new();
    for (moves, pair) in pairs {
        if moves > pairs[0].0.min(pairs[1].0) {
            continue;
        }
        let [left, right] = [0, 1].map(|i| {
            let mut paths = Vec::new();
            walks([starts[i]; 4], 0, bays[pair[i]], &mut paths);
            paths
        });
        for a in &left {
            for b in &right {
                if (1..=3).any(|t| a[t] == b[t] || (a[t] == b[t - 1] && b[t] == a[t - 1])) {
                    continue;
                }
                let rows = [*a, *b];
                let mut parked = [0; 2];
                for (row, j) in rows.iter().zip(pair) {
                    parked[j] = row.iter().position(|&p| p == bays[j]).unwrap();
                }
                choices.push(Choice {
                    rows,
                    parked,
                    moves,
                });
            }
        }
    }
    choices
}

fn choose(choices: &[Choice], due: &[usize; 2]) -> Option<BayRescue> {
    let best = choices
        .iter()
        .filter(|c| (0..2).all(|i| c.parked[i].saturating_sub(due[i]) <= 1))
        .min_by_key(|c| (0..2).filter(|&i| c.parked[i] > due[i]).count())?;
    Some(BayRescue {
        moves: best.moves,
        delayed: (0..2).filter(|&i| best.parked[i] > due[i]).collect(),
        plan: MapfPlan::new(
            best.rows
                .iter()
                .enumerate()
                .map(|(i, row)| MapfAgentPath::new(i.to_string(), row.to_vec()))
                .collect(),
        ),
    })
}

fn check(
    grid: &Grid,
    starts: &[Point],
    bays: &[Point],
    horizon: usize,
    due: &[usize],
    answer: &BayRescue,
) {
    let mut problem = MapfProblem {
        problem_id: "dated".into(),
        grid: grid.clone(),
        agents: Vec::new(),
        objective: MapfObjective::SumOfCosts,
    };
    let mut moves = 0;
    let mut delayed = Vec::new();
    assert_eq!(answer.plan.agent_paths.len(), starts.len());
    for (i, row) in answer.plan.agent_paths.iter().enumerate() {
        assert_eq!(row.agent_id, i.to_string());
        assert_eq!(row.positions.len(), horizon + 1);
        let goal = row.positions[horizon];
        let j = bays.iter().position(|&p| p == goal).unwrap();
        problem
            .agents
            .push(MapfAgent::new(i.to_string(), starts[i], goal));
        moves += row.positions.windows(2).filter(|p| p[0] != p[1]).count();
        let parked = row
            .positions
            .iter()
            .rposition(|&p| p != goal)
            .map_or(0, |t| t + 1);
        if parked > due[j] {
            assert_eq!(parked - due[j], 1);
            delayed.push(j);
        }
    }
    delayed.sort_unstable();
    assert_eq!(answer.delayed, delayed);
    assert_eq!(answer.moves, moves);
    assert!(problem.validate_plan(&answer.plan).valid);
}
