//! Minimum-change rerouting after one closure. Both methods produce a list
//! of changed IDs and a full schedule, including waits through the deadline.
//! Timings include reading the schedule. `repair` validates the issued orders
//! on each call; the joint search assumes valid inputs.

use std::hint::black_box;

use condor::{
    Cell, Grid, MapfAgent, MapfAgentPath, MapfObjective, MapfPlan, MapfProblem, MapfStarterPlanner,
    Point, Reroute, RerouteError, reroute_after_closure,
};
use criterion::Criterion;

use super::{hops, play};

struct Dispatch {
    problem: MapfProblem,
    issued: MapfPlan,
}

impl Dispatch {
    fn new(grid: Grid, orders: &[(&str, &[usize])]) -> Self {
        let mut agents = Vec::new();
        let mut rows = Vec::new();
        for &(name, cells) in orders {
            let track: Vec<_> = cells.iter().map(|&i| grid.point_from_index(i)).collect();
            agents.push(MapfAgent::new(name, track[0], *track.last().unwrap()));
            rows.push(MapfAgentPath::new(name, track));
        }
        rows.rotate_right(1); // Issued tracks match agents by ID, not row index.
        let issued = MapfPlan::new(rows);
        let problem = MapfProblem {
            grid,
            agents,
            problem_id: "dispatch".into(),
            objective: MapfObjective::Makespan,
        };
        assert!(problem.validate_plan(&issued).valid);
        Self { problem, issued }
    }

    // The first i rows have already moved this tick. Score complete plans
    // by changed agent count, not by the number of changed positions.
    fn joint(&self, h: usize, closed: Point) -> Option<Reroute> {
        fn visit(
            dispatch: &Dispatch,
            h: usize,
            closed: Point,
            rows: &mut [MapfAgentPath],
            i: usize,
            best: &mut Option<Reroute>,
        ) {
            let tick = rows[i].positions.len();
            if tick > h {
                let mut changed_ids = Vec::new();
                for row in rows.iter() {
                    let old = dispatch
                        .issued
                        .agent_paths
                        .iter()
                        .find(|r| r.agent_id == row.agent_id)
                        .unwrap();
                    // A matching prefix ends at the goal. Parking forces the rest.
                    if !row.positions.starts_with(&old.positions) {
                        changed_ids.push(row.agent_id.clone());
                    }
                }
                if best
                    .as_ref()
                    .is_none_or(|b| changed_ids.len() < b.changed_ids.len())
                {
                    *best = Some(Reroute {
                        plan: MapfPlan::new(rows.to_vec()),
                        changed_ids,
                    });
                }
                return;
            }
            let from = rows[i].positions[tick - 1];
            let goal = dispatch.problem.agents[i].goal;
            for to in dispatch
                .problem
                .grid
                .neighbors4(from)
                .into_iter()
                .chain([from])
            {
                if to == closed || (from == goal && to != goal) || hops(to, goal) > h - tick {
                    continue;
                }
                if rows[..i].iter().any(|r| {
                    r.positions[tick] == to
                        || (r.positions[tick - 1] == to && r.positions[tick] == from)
                }) {
                    continue;
                }
                rows[i].positions.push(to);
                let next = (i + 1) % rows.len();
                visit(dispatch, h, closed, rows, next, best);
                rows[i].positions.pop();
            }
        }
        let mut rows: Vec<_> = self
            .problem
            .agents
            .iter()
            .map(|a| MapfAgentPath::new(&a.agent_id, vec![a.start]))
            .collect();
        let mut best = None;
        visit(self, h, closed, &mut rows, 0, &mut best);
        best
    }

    fn check(&self, plan: &MapfPlan, h: usize, closed: Point) -> Vec<&String> {
        let mut edited = self.problem.clone();
        edited.grid.set_cell(closed, Cell::Blocked).unwrap();
        assert!(edited.validate_plan(plan).valid);
        let mut changed = Vec::new();
        for (agent, row) in self.problem.agents.iter().zip(&plan.agent_paths) {
            assert_eq!(row.agent_id, agent.agent_id);
            assert_eq!(row.positions.len(), h + 1);
            let old = self
                .issued
                .agent_paths
                .iter()
                .find(|r| r.agent_id == agent.agent_id)
                .unwrap();
            if (0..=h)
                .any(|t| row.positions[t] != old.positions.get(t).copied().unwrap_or(agent.goal))
            {
                changed.push(&agent.agent_id);
            }
        }
        changed
    }

    fn compare(&self, c: &mut Criterion, case: &str, h: usize, closed: Point, minimum: usize) {
        let repair = || {
            reroute_after_closure(black_box(&self.problem), black_box(&self.issued), h, closed)
                .unwrap()
                .unwrap()
        };
        let joint = || black_box(self).joint(h, closed).unwrap();
        for (method, solve) in [
            ("repair", &repair as &dyn Fn() -> Reroute),
            ("joint", &joint),
        ] {
            let answer = solve();
            let changed = self.check(&answer.plan, h, closed);
            assert_eq!(changed.len(), minimum);
            assert!(answer.changed_ids.iter().eq(changed));
            c.bench_function(&format!("reroute/{case}/{method}"), |b| {
                b.iter(|| {
                    let answer = solve();
                    black_box(&answer.changed_ids);
                    play(&answer.plan);
                })
            });
        }
    }
}

pub(super) fn run(c: &mut Criterion) {
    let line = Dispatch::new(
        Grid::new(4, 2).unwrap(),
        &[("Zoe", &[0, 4, 5]), ("Ari", &[2, 1]), ("Kai", &[3, 2])],
    );
    let door = Point::new(0, 1);
    assert_eq!(
        reroute_after_closure(&line.problem, &line.issued, 257, door),
        Err(RerouteError::Limit)
    );
    line.compare(c, "cascade", 2, door, 3);
    line.compare(c, "unchanged", 2, Point::new(3, 1), 0);

    // Extending the horizon from three to five ticks preserves one more order.
    let corner = Dispatch::new(
        Grid::new(3, 3).unwrap(),
        &[
            ("Zoe", &[0, 3, 4]),
            ("Ari", &[1, 0, 3]),
            ("Kai", &[2, 5, 8, 7]),
        ],
    );
    let exit = Point::new(2, 2);
    corner.compare(c, "tight", 3, exit, 3);
    corner.compare(c, "slack", 5, exit, 2);

    // The starter planner changes both tracks; repair can retain Ari's wait.
    let rows = Dispatch::new(
        Grid::new(3, 3).unwrap(),
        &[("Zoe", &[0, 1, 2]), ("Ari", &[6, 6, 7, 8])],
    );
    let middle = Point::new(1, 0);
    assert_eq!(rows.joint(3, middle), None);
    assert_eq!(
        reroute_after_closure(&rows.problem, &rows.issued, 3, middle),
        Ok(None)
    );
    rows.compare(c, "detour", 4, middle, 1);
    let mut edited = rows.problem.clone();
    edited.grid.set_cell(middle, Cell::Blocked).unwrap();
    let fresh = MapfStarterPlanner::new(4).plan(&edited);
    assert_eq!(rows.check(fresh.solved_plan().unwrap(), 4, middle).len(), 2);
}
