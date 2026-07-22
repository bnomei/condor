use condor::{
    Cell, Grid, InterpolatedExpectedKind, Point, query_interpolated_grid,
    replanning::interpolated_path_cost,
};
use condor_harness::replanning::load_interpolated_replan_trace_pack;

fn approx_eq(left: f64, right: f64) {
    let delta = (left - right).abs();
    assert!(
        delta <= 1e-9,
        "expected {left} ~= {right}, delta was {delta}"
    );
}

#[test]
fn interpolated_trace_pack_validates_expected_outcomes_and_witness_costs() {
    let pack = load_interpolated_replan_trace_pack().expect("interpolated pack should load");

    for trace in &pack.traces {
        let mut grid = Grid::new(trace.width, trace.height).expect("grid dimensions are valid");
        for blocked in &trace.initial_blocked {
            grid.set_cell(Point::new(blocked[0], blocked[1]), Cell::Blocked)
                .expect("fixture blocked cell should be valid");
        }

        let request = trace.request();
        for (step_index, step) in trace.steps.iter().enumerate() {
            if step_index > 0 {
                for cell_update in &step.cell_updates {
                    grid.set_cell(
                        Point::new(cell_update.point[0], cell_update.point[1]),
                        cell_update.cell.into(),
                    )
                    .expect("fixture cell update should be valid");
                }
                for cost_update in &step.cost_updates {
                    let updated = grid.set_traversal_cost(
                        Point::new(cost_update.point[0], cost_update.point[1]),
                        cost_update.cost,
                    );
                    assert!(
                        matches!(updated, Ok(())),
                        "trace {} step {} should accept traversal cost updates",
                        trace.trace_id,
                        step_index
                    );
                }
            }

            let query = query_interpolated_grid(&grid, request);
            match step.expected_kind {
                InterpolatedExpectedKind::Found => {
                    assert!(
                        matches!(query, condor::InterpolatedQueryResult::Connected { .. }),
                        "trace {} step {} should remain connected",
                        trace.trace_id,
                        step_index
                    );
                    let witness = step.witness_points();
                    assert_eq!(witness.first().copied(), Some(request.start));
                    assert_eq!(witness.last().copied(), Some(request.goal));
                    let derived_cost = interpolated_path_cost(&grid, &witness, pack.cost_model)
                        .expect("found steps should have a valid witness path");
                    approx_eq(
                        derived_cost,
                        step.expected_cost.expect("found steps need expected cost"),
                    );
                }
                InterpolatedExpectedKind::NoPath => {
                    assert!(
                        matches!(query, condor::InterpolatedQueryResult::NoPath { .. }),
                        "trace {} step {} should report no-path",
                        trace.trace_id,
                        step_index
                    );
                }
                InterpolatedExpectedKind::PartialPath => {
                    panic!(
                        "trace {} step {} should not require partial-path on the fixed interpolated foundation pack",
                        trace.trace_id, step_index
                    );
                }
                InterpolatedExpectedKind::Fallback => {
                    panic!(
                        "trace {} step {} should not require fallback on the fixed interpolated foundation pack",
                        trace.trace_id, step_index
                    );
                }
                InterpolatedExpectedKind::InvalidStart => {
                    assert!(
                        matches!(query, condor::InterpolatedQueryResult::InvalidStart),
                        "trace {} step {} should report invalid-start",
                        trace.trace_id,
                        step_index
                    );
                }
                InterpolatedExpectedKind::InvalidGoal => {
                    assert!(
                        matches!(query, condor::InterpolatedQueryResult::InvalidGoal),
                        "trace {} step {} should report invalid-goal",
                        trace.trace_id,
                        step_index
                    );
                }
            }
        }
    }
}
