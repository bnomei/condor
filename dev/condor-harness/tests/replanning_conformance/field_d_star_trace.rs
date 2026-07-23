use condor::{
    Cell, FieldDStar, Grid, InterpolatedExpectedKind, Point,
    replanning::{InterpolatedGridReplanner, interpolated_path_cost},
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
fn field_d_star_matches_interpolated_trace_pack_outcomes_and_costs() {
    let pack = load_interpolated_replan_trace_pack().expect("interpolated pack should load");

    for trace in &pack.traces {
        let mut grid = Grid::new(trace.width, trace.height).expect("grid dimensions are valid");
        for blocked in &trace.initial_blocked {
            grid.set_cell(Point::new(blocked[0], blocked[1]), Cell::Blocked)
                .expect("fixture blocked cell should be valid");
        }

        let mut replanner = FieldDStar::new();
        let request = trace.request();

        for (step_index, step) in trace.steps.iter().enumerate() {
            let result = if step_index == 0 {
                replanner.initialize(&grid, request)
            } else {
                for cell_update in &step.cell_updates {
                    let point = Point::new(cell_update.point[0], cell_update.point[1]);
                    let cell: Cell = cell_update.cell.into();
                    grid.set_cell(point, cell)
                        .expect("fixture cell update should be valid");
                    replanner.update_cell(point, cell);
                }
                for cost_update in &step.cost_updates {
                    let point = Point::new(cost_update.point[0], cost_update.point[1]);
                    let updated = grid.set_traversal_cost(point, cost_update.cost);
                    assert!(
                        matches!(updated, Ok(())),
                        "trace {} step {} should accept traversal cost updates",
                        trace.trace_id,
                        step_index
                    );
                    assert_eq!(replanner.update_cost(point, cost_update.cost), Ok(()));
                }
                replanner.replan()
            };

            match step.expected_kind {
                InterpolatedExpectedKind::Found => {
                    let outcome = result.expect("fixture request should be valid");
                    assert_eq!(outcome.expected_kind(), InterpolatedExpectedKind::Found);
                    let path = outcome
                        .path_outcome()
                        .expect("found result should expose a path")
                        .path();
                    let expected_cost = step.expected_cost.expect("found steps need expected cost");
                    let derived_cost =
                        interpolated_path_cost(&grid, path.points(), pack.cost_model)
                            .expect("found result should produce a valid interpolated path");
                    approx_eq(path.cost(), expected_cost);
                    approx_eq(derived_cost, expected_cost);
                    assert_eq!(path.start(), request.start);
                    assert_eq!(path.goal(), request.goal);
                }
                InterpolatedExpectedKind::NoPath => {
                    let outcome = result.expect("fixture request should be valid");
                    assert!(matches!(
                        outcome.expected_kind(),
                        InterpolatedExpectedKind::NoPath | InterpolatedExpectedKind::Fallback
                    ));
                }
                InterpolatedExpectedKind::PartialPath => {
                    panic!(
                        "trace {} step {} should not require partial-path on the fixed FieldDStar pack",
                        trace.trace_id, step_index
                    );
                }
                InterpolatedExpectedKind::Fallback => {
                    panic!(
                        "trace {} step {} should not require fallback on the fixed FieldDStar pack",
                        trace.trace_id, step_index
                    );
                }
                InterpolatedExpectedKind::InvalidStart => {
                    assert!(
                        matches!(
                            result,
                            Err(condor::InterpolatedSearchError::InvalidStart { .. })
                        ),
                        "trace {} step {} should report invalid-start",
                        trace.trace_id,
                        step_index
                    );
                }
                InterpolatedExpectedKind::InvalidGoal => {
                    assert!(
                        matches!(
                            result,
                            Err(condor::InterpolatedSearchError::InvalidGoal { .. })
                        ),
                        "trace {} step {} should report invalid-goal",
                        trace.trace_id,
                        step_index
                    );
                }
            }
        }
    }
}
