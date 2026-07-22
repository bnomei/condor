use condor::{
    DynamicNavmeshState, DynamicNavmeshUpdate, Navmesh, NavmeshQuery, NavmeshQueryResult, Point2,
    PreparedNavmesh, PreparedNavmeshBuilder, StaticPreparedNavmeshBuilder,
};
use condor_harness::navmesh::{
    DynamicNavmeshQueryExpectation, load_dynamic_navmesh_update_trace_pack,
};

#[test]
fn dynamic_update_trace_pack_covers_required_availability_transitions() {
    let pack =
        load_dynamic_navmesh_update_trace_pack().expect("dynamic navmesh trace pack should load");

    assert_eq!(pack.pack_id, "dynamic-navmesh-update-pack-v0-alpha");
    assert_eq!(pack.format_version, 1);

    let trace_ids = pack
        .traces
        .iter()
        .map(|trace| trace.trace_id.as_str())
        .collect::<Vec<_>>();
    assert!(trace_ids.contains(&"connected-to-no-path-disable-portal"));
    assert!(trace_ids.contains(&"no-path-to-connected-enable-portal"));
    assert!(trace_ids.contains(&"no-path-to-connected-enable-cell"));
    assert!(trace_ids.contains(&"invalid-start-after-cell-disable"));
    assert!(trace_ids.contains(&"all-disabled-cells-invalid-start"));
    assert!(trace_ids.contains(&"prepared-rebuild-parity-toggle-cell"));
}

#[test]
fn dynamic_updates_materialize_expected_raw_query_results() {
    let pack =
        load_dynamic_navmesh_update_trace_pack().expect("dynamic navmesh trace pack should load");

    for trace in &pack.traces {
        let mut state = trace.initial_state().unwrap_or_else(|error| {
            panic!("{} initial state should load: {error}", trace.trace_id)
        });

        for step in &trace.steps {
            state
                .apply_update(&step.update)
                .unwrap_or_else(|error| panic!("{} update should apply: {error}", step.step_id));
            assert!(
                state.prepared_stale(),
                "{} should mark prepared data stale after an availability update",
                step.step_id
            );

            let navmesh = state.materialize().unwrap_or_else(|error| {
                panic!(
                    "{} materialized navmesh should validate: {error}",
                    step.step_id
                )
            });
            let actual =
                DynamicNavmeshQueryExpectation::from_result(&navmesh, navmesh.query(trace.query));
            assert_eq!(
                actual, step.expected_raw_result,
                "{} raw result should match fixture expectation",
                step.step_id
            );
        }
    }
}

#[test]
fn rebuilt_prepared_navmesh_matches_raw_dynamic_snapshot() {
    let pack =
        load_dynamic_navmesh_update_trace_pack().expect("dynamic navmesh trace pack should load");
    let builder = StaticPreparedNavmeshBuilder;

    for trace in &pack.traces {
        let mut state = trace.initial_state().unwrap_or_else(|error| {
            panic!("{} initial state should load: {error}", trace.trace_id)
        });

        for step in &trace.steps {
            state
                .apply_update(&step.update)
                .unwrap_or_else(|error| panic!("{} update should apply: {error}", step.step_id));
            let navmesh = state.materialize().unwrap_or_else(|error| {
                panic!(
                    "{} materialized navmesh should validate: {error}",
                    step.step_id
                )
            });

            let prepared = builder
                .preprocess(&navmesh)
                .unwrap_or_else(|error| panic!("{} rebuild should succeed: {error}", step.step_id));
            let raw = navmesh.query(trace.query);
            let rebuilt = prepared.query(trace.query);
            assert_same_query_result(raw, rebuilt, &step.step_id);

            let rebuilt_expectation =
                DynamicNavmeshQueryExpectation::from_result(prepared.navmesh(), rebuilt);
            assert_eq!(
                rebuilt_expectation, step.expected_rebuilt_prepared_result,
                "{} rebuilt prepared result should match fixture expectation",
                step.step_id
            );

            assert!(
                state.prepared_stale(),
                "{} should remain stale after a manual rebuild; only the rebuild-backed helper clears stale status",
                step.step_id
            );
        }
    }
}

#[test]
fn dynamic_updates_reject_unknown_cells_and_portals() {
    let pack =
        load_dynamic_navmesh_update_trace_pack().expect("dynamic navmesh trace pack should load");
    let mut state = pack.traces[0]
        .initial_state()
        .expect("initial state should load");

    let missing_cell = state
        .apply_update(&DynamicNavmeshUpdate::set_cell_enabled("missing", false))
        .expect_err("missing cell update should fail");
    assert!(missing_cell.to_string().contains("missing cell"));

    let missing_portal = state
        .apply_update(&DynamicNavmeshUpdate::set_portal_enabled(
            "left", "missing", false,
        ))
        .expect_err("missing portal update should fail");
    assert!(missing_portal.to_string().contains("missing portal"));
}

#[test]
fn all_disabled_dynamic_snapshot_queries_as_invalid_start() {
    let pack =
        load_dynamic_navmesh_update_trace_pack().expect("dynamic navmesh trace pack should load");
    let trace = pack
        .traces
        .iter()
        .find(|trace| trace.trace_id == "all-disabled-cells-invalid-start")
        .expect("trace pack should include all-disabled coverage");
    let mut state = trace.initial_state().expect("initial state should load");

    for step in &trace.steps {
        state
            .apply_update(&step.update)
            .unwrap_or_else(|error| panic!("{} update should apply: {error}", step.step_id));
    }

    let navmesh = state
        .materialize()
        .expect("all-disabled dynamic snapshot should materialize");
    assert!(navmesh.cells().is_empty());
    assert!(navmesh.portals().is_empty());
    assert_eq!(navmesh.query(trace.query), NavmeshQueryResult::InvalidStart);

    let prepared = StaticPreparedNavmeshBuilder
        .preprocess(&navmesh)
        .expect("empty dynamic snapshot should support prepared rebuild");
    assert_eq!(
        prepared.query(trace.query),
        NavmeshQueryResult::InvalidStart
    );
}

#[test]
fn dynamic_navmesh_base_still_requires_at_least_one_cell() {
    let error = DynamicNavmeshState::new(Navmesh::new(Vec::new(), Vec::new()))
        .expect_err("empty base navmesh should be rejected");
    assert!(error.to_string().contains("at least one cell"));

    let empty_snapshot = Navmesh::new(Vec::new(), Vec::new());
    empty_snapshot
        .validate()
        .expect("empty materialized dynamic snapshots should validate");
    assert_eq!(
        empty_snapshot.query(NavmeshQuery::new(
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 1.0)
        )),
        NavmeshQueryResult::InvalidStart
    );
}

fn assert_same_query_result(expected: NavmeshQueryResult, actual: NavmeshQueryResult, label: &str) {
    match (expected, actual) {
        (NavmeshQueryResult::InvalidStart, NavmeshQueryResult::InvalidStart)
        | (NavmeshQueryResult::InvalidGoal, NavmeshQueryResult::InvalidGoal) => {}
        (
            NavmeshQueryResult::Connected {
                start_cell: expected_start,
                goal_cell: expected_goal,
            },
            NavmeshQueryResult::Connected {
                start_cell: actual_start,
                goal_cell: actual_goal,
            },
        )
        | (
            NavmeshQueryResult::NoPath {
                start_cell: expected_start,
                goal_cell: expected_goal,
            },
            NavmeshQueryResult::NoPath {
                start_cell: actual_start,
                goal_cell: actual_goal,
            },
        ) => assert_eq!(
            (actual_start, actual_goal),
            (expected_start, expected_goal),
            "query cell resolution mismatch for '{label}'"
        ),
        (expected, actual) => {
            panic!("query result mismatch for '{label}': expected {expected:?}, got {actual:?}");
        }
    }
}
