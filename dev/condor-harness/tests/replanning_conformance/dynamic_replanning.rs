use condor::{DStarLite, Grid, GridReplanner, LifelongPlanningAStar, Point, SearchRequest};
use condor_harness::replanning::load_replan_trace_pack;

#[test]
fn lpa_star_preserves_optimality_across_updates() {
    run_replanning_trace_compatibility::<LifelongPlanningAStar>("LPA*");
}

#[test]
fn d_star_lite_preserves_optimality_across_updates() {
    run_replanning_trace_compatibility::<DStarLite>("D* Lite");
}

fn run_replanning_trace_compatibility<Replanner>(replanner_name: &str)
where
    Replanner: GridReplanner + Default,
{
    let pack = load_replan_trace_pack().expect("replan pack should load");
    let mut replanner = Replanner::default();

    for trace in &pack.traces {
        let mut grid = Grid::new(trace.width, trace.height).expect("grid dimensions are valid");
        for blocked in &trace.initial_blocked {
            grid.set_cell(Point::new(blocked[0], blocked[1]), condor::Cell::Blocked)
                .expect("fixture blocked cell should be valid");
        }

        let request = SearchRequest::new(
            Point::new(trace.initial_start[0], trace.initial_start[1]),
            Point::new(trace.initial_goal[0], trace.initial_goal[1]),
        );

        let result = replanner
            .initialize(&grid, request)
            .expect("test request should be valid");
        assert!(
            result.is_found(),
            "{replanner_name} should find an initial path"
        );
        assert_eq!(
            result.path().map(|path| path.cost()),
            trace.steps[0].expected_cost
        );

        for (i, step) in trace.steps.iter().enumerate().skip(1) {
            for cell_update in &step.cell_updates {
                replanner.update_cell(
                    Point::new(cell_update.point[0], cell_update.point[1]),
                    cell_update.cell.into(),
                );
            }

            let result = replanner.replan().expect("test request should be valid");
            if let Some(expected) = step.expected_cost {
                // In discrete-traces.toml, zero means the update disconnected the endpoints.
                if expected == 0 {
                    assert!(
                        !result.is_found(),
                        "Trace {trace_id} Step {step} for {replanner_name} should have no path",
                        trace_id = trace.trace_id,
                        step = i
                    );
                } else {
                    assert!(
                        result.is_found(),
                        "Trace {trace_id} Step {step} for {replanner_name} should find a path",
                        trace_id = trace.trace_id,
                        step = i
                    );
                    assert_eq!(
                        result.path().map(|path| path.cost()),
                        Some(expected),
                        "Trace {trace_id} Step {step} cost mismatch for {replanner_name}",
                        trace_id = trace.trace_id,
                        step = i
                    );
                }
            }
        }
    }
}
