use condor::{
    DynamicNavmeshQueryExpectation, DynamicNavmeshUpdate, DynamicPreparedNavmeshQuery,
    DynamicPreparedNavmeshRebuildStatus, NavmeshQueryResult, PreparedNavmesh,
    PreparedNavmeshBuilder, StaticPreparedNavmeshBuilder, load_dynamic_navmesh_update_trace_pack,
};

#[test]
fn rebuild_backed_helper_applies_ordered_updates_and_returns_metadata() {
    let pack =
        load_dynamic_navmesh_update_trace_pack().expect("dynamic navmesh trace pack should load");
    let trace = pack
        .traces
        .iter()
        .find(|trace| trace.trace_id == "no-path-to-connected-enable-portal")
        .expect("trace pack should include portal toggle coverage");
    let mut state = trace.initial_state().expect("initial state should load");
    let builder = StaticPreparedNavmeshBuilder;

    let result = DynamicPreparedNavmeshQuery::run(
        &mut state,
        [
            DynamicNavmeshUpdate::set_portal_enabled("left", "right", true),
            DynamicNavmeshUpdate::set_portal_enabled("left", "right", false),
        ],
        trace.query,
        &builder,
    )
    .expect("rebuild-backed query helper should succeed");

    assert_same_query_result(result.raw_result, result.rebuilt_prepared_result, "ordered");
    assert_eq!(
        DynamicNavmeshQueryExpectation::from_result(
            &result.materialized_navmesh,
            result.raw_result
        ),
        DynamicNavmeshQueryExpectation::no_path("left", "right")
    );
    assert_eq!(result.metadata.builder_name, "static-prepared-navmesh");
    assert_eq!(result.metadata.applied_update_count, 2);
    assert!(!result.metadata.prepared_stale_before_updates);
    assert!(result.metadata.prepared_stale_after_updates);
    assert!(!result.metadata.prepared_stale_after_rebuild);
    assert_eq!(result.metadata.materialized_cell_count, 2);
    assert_eq!(result.metadata.materialized_portal_count, 0);
    assert_eq!(
        result.metadata.rebuild_status,
        DynamicPreparedNavmeshRebuildStatus::RebuiltFromMaterializedSnapshot
    );
    assert_eq!(
        result.metadata.rebuild_status.as_str(),
        "rebuilt-from-materialized-snapshot"
    );
    assert_eq!(
        result.prepared_navmesh.navmesh(),
        &result.materialized_navmesh
    );
    assert!(
        !state.prepared_stale(),
        "helper should clear stale status after the rebuild"
    );
}

#[test]
fn held_prepared_snapshot_keeps_pre_update_topology_until_rebuilt() {
    // A PreparedNavmesh is an immutable snapshot: applying a dynamic update
    // marks the state stale but does not mutate a previously built prepared
    // object, which keeps routing against the pre-update topology. Only a
    // rebuild (here via the helper) observes the disabled portal. This pins the
    // documented snapshot/rebuild contract (Devana dynamic-navmesh-stale-prepared:
    // by design, not auto-invalidating held snapshots).
    let pack =
        load_dynamic_navmesh_update_trace_pack().expect("dynamic navmesh trace pack should load");
    let trace = pack
        .traces
        .iter()
        .find(|trace| trace.trace_id == "connected-to-no-path-disable-portal")
        .expect("trace pack should include connected-to-no-path coverage");
    let mut state = trace.initial_state().expect("initial state should load");
    let builder = StaticPreparedNavmeshBuilder;

    // Build a prepared snapshot before any update: start and goal are connected.
    let snapshot = state
        .materialize()
        .expect("initial snapshot should materialize");
    let held = builder
        .preprocess(&snapshot)
        .expect("initial snapshot should support prepared rebuild");
    assert!(
        matches!(held.query(trace.query), NavmeshQueryResult::Connected { .. }),
        "held prepared should start connected"
    );

    // Disable the shared portal. The state is now stale, but the held snapshot
    // is detached and unchanged.
    state
        .apply_update(&DynamicNavmeshUpdate::set_portal_enabled(
            "left", "right", false,
        ))
        .expect("portal disable should apply");
    assert!(state.prepared_stale());

    // Held prepared still reports the pre-update Connected result by design...
    assert!(
        matches!(held.query(trace.query), NavmeshQueryResult::Connected { .. }),
        "held prepared keeps pre-update topology until rebuilt"
    );
    // ...while a fresh materialization reflects the disabled portal...
    let updated = state
        .materialize()
        .expect("updated snapshot should materialize");
    assert!(matches!(
        updated.query(trace.query),
        NavmeshQueryResult::NoPath { .. }
    ));
    // ...and the rebuild-backed helper returns the current (no-path) result.
    let result = DynamicPreparedNavmeshQuery::run(
        &mut state,
        std::iter::empty::<DynamicNavmeshUpdate>(),
        trace.query,
        &builder,
    )
    .expect("rebuild helper should succeed");
    assert!(matches!(
        result.rebuilt_prepared_result,
        NavmeshQueryResult::NoPath { .. }
    ));
    assert!(!state.prepared_stale());
}

#[test]
fn rebuild_backed_helper_matches_trace_expectations_after_each_update() {
    let pack =
        load_dynamic_navmesh_update_trace_pack().expect("dynamic navmesh trace pack should load");
    let builder = StaticPreparedNavmeshBuilder;

    for trace in &pack.traces {
        let mut state = trace.initial_state().unwrap_or_else(|error| {
            panic!("{} initial state should load: {error}", trace.trace_id)
        });

        for step in &trace.steps {
            let result = DynamicPreparedNavmeshQuery::run(
                &mut state,
                [step.update.clone()],
                trace.query,
                &builder,
            )
            .unwrap_or_else(|error| {
                panic!(
                    "{} rebuild-backed query should succeed: {error}",
                    step.step_id
                )
            });

            assert_same_query_result(
                result.raw_result,
                result.rebuilt_prepared_result,
                &step.step_id,
            );
            assert_eq!(
                DynamicNavmeshQueryExpectation::from_result(
                    &result.materialized_navmesh,
                    result.raw_result
                ),
                step.expected_raw_result,
                "{} raw result should match fixture expectation",
                step.step_id
            );
            assert_eq!(
                DynamicNavmeshQueryExpectation::from_result(
                    result.prepared_navmesh.navmesh(),
                    result.rebuilt_prepared_result
                ),
                step.expected_rebuilt_prepared_result,
                "{} rebuilt prepared result should match fixture expectation",
                step.step_id
            );
            assert!(
                !state.prepared_stale(),
                "{} should leave state marked rebuilt",
                step.step_id
            );
        }
    }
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
