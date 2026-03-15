use condor::{
    Grid, LifelongPlanningAStar, Point, SearchRequest, load_replan_trace_pack,
    replanning::GridReplanner,
};

#[test]
fn lpa_star_preserves_optimality_across_updates() {
    let pack = load_replan_trace_pack().expect("replan pack should load");
    let mut replanner = LifelongPlanningAStar::new();

    for trace in &pack.traces {
        let mut grid = Grid::new(trace.width, trace.height);
        for blocked in &trace.initial_blocked {
            grid.set_cell(Point::new(blocked[0], blocked[1]), condor::Cell::Blocked);
        }

        let request = SearchRequest::new(
            Point::new(trace.initial_start[0], trace.initial_start[1]),
            Point::new(trace.initial_goal[0], trace.initial_goal[1]),
        );

        let result = replanner.initialize(&grid, request);
        assert!(result.is_found());
        assert_eq!(result.stats.path_cost, trace.steps[0].expected_cost);

        for (i, step) in trace.steps.iter().enumerate().skip(1) {
            for cell_update in &step.cell_updates {
                replanner.update_cell(
                    Point::new(cell_update.point[0], cell_update.point[1]),
                    cell_update.cell.into(),
                );
            }

            let result = replanner.replan();
            if let Some(expected) = step.expected_cost {
                if expected == 0 {
                    assert!(
                        !result.is_found(),
                        "Trace {} Step {} should have no path",
                        trace.trace_id,
                        i
                    );
                } else {
                    assert!(
                        result.is_found(),
                        "Trace {} Step {} should find a path",
                        trace.trace_id,
                        i
                    );
                    assert_eq!(
                        result.stats.path_cost,
                        Some(expected),
                        "Trace {} Step {} cost mismatch",
                        trace.trace_id,
                        i
                    );
                }
            }
        }
    }
}
