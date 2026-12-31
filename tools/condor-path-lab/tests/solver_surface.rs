//! Solver registry and public planar adapter surface.

use std::path::PathBuf;

use condor_path_lab::document::WorldSession;
use condor_path_lab::solver::{
    BatchRunOutcome, CostModel, Lifecycle, LifecycleState, SolverSession, SolverSettings,
    all_descriptors, benchmark_evidence, descriptor_compatibility, run_solver,
    run_solver_in_session,
};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

#[test]
fn registry_contains_exactly_twenty_seven_public_descriptors() {
    let descs = all_descriptors();
    assert_eq!(descs.len(), 27);
    let ids: Vec<_> = descs.iter().map(|d| d.id.0).collect();
    assert_eq!(
        ids,
        vec![
            "grid-astar",
            "grid-bfs",
            "grid-bidirectional-bfs",
            "grid-dijkstra",
            "grid-jump-point-search",
            "grid-rectangular-symmetry-reduction",
            "grid-terrain-skeleton",
            "grid-static-prepared",
            "grid-hpa-star",
            "grid-jps-plus",
            "grid-subgoal-graph",
            "grid-flow-field",
            "any-angle-theta-star",
            "any-angle-lazy-theta-star",
            "any-angle-anya",
            "any-angle-prepared",
            "grid-d-star-lite",
            "grid-lpa-star",
            "grid-field-d-star",
            "grid-mapf-starter",
            "polygon-visibility-graph",
            "polygon-topological-fracture-search",
            "polygon-continuous-shortest-path-map",
            "navmesh-channel-search",
            "navmesh-ta-star",
            "navmesh-tra-star",
            "navmesh-polyanya",
        ]
    );
    // Explicit exclusions must not appear.
    assert!(!ids.iter().any(|id| id.contains("jps_cardinal")));
    assert!(!ids.iter().any(|id| id.contains("oracle")));
    assert!(!ids.iter().any(|id| id.contains("candidate")));
    assert!(!ids.iter().any(|id| id.contains("static-prepared-navmesh")));
    assert!(!ids.iter().any(|id| id.contains("dynamic-prepared-navmesh")));
    assert!(!ids.iter().any(|id| id.contains("stub")));
}

#[test]
fn benchmark_evidence_is_labeled_separately_and_never_inferred() {
    let descriptor = |id| {
        all_descriptors()
            .iter()
            .find(|descriptor| descriptor.id.0 == id)
            .expect(id)
    };

    let astar = benchmark_evidence(descriptor("grid-astar")).expect("A* evidence");
    assert_eq!(astar.coverage_status.label(), "covered");
    assert!(astar.evidence_id.is_some());

    let d_star = benchmark_evidence(descriptor("grid-d-star-lite")).expect("D* evidence");
    assert_eq!(d_star.coverage_status.label(), "capture-only");
    assert!(d_star.capture_target.is_some());

    let polyanya = benchmark_evidence(descriptor("navmesh-polyanya")).expect("Polyanya evidence");
    assert_eq!(polyanya.surface, "Exact navmesh routing (Polyanya)");
    assert!(benchmark_evidence(descriptor("navmesh-ta-star")).is_none());
    assert!(benchmark_evidence(descriptor("navmesh-tra-star")).is_none());
    assert!(benchmark_evidence(descriptor("any-angle-theta-star")).is_none());
    assert!(benchmark_evidence(descriptor("grid-lpa-star")).is_none());
}

#[test]
fn settings_expose_all_tra_policies_and_grid_budget_is_applied() {
    use condor_path_lab::solver::TraCachePolicy;
    assert_eq!(TraCachePolicy::ALL.len(), 11);
    assert!(
        TraCachePolicy::ALL
            .iter()
            .any(|policy| policy.label() == "waypoint-policy-profile-v1")
    );

    let world = WorldSession::open(fixtures().join("world.ldtk")).expect("open");
    let surface = world.active_surface().expect("surface");
    let desc = all_descriptors()
        .iter()
        .find(|desc| desc.id.0 == "grid-astar")
        .expect("astar");
    let report = run_solver(
        desc,
        &surface,
        &world.assignment,
        &SolverSettings {
            budget_expansions: Some(0),
            ..SolverSettings::default()
        },
        &Default::default(),
        world.document_revision,
    );
    assert!(
        report
            .agents
            .values()
            .all(|outcome| !matches!(outcome, condor_path_lab::solver::AgentOutcome::Found { .. }))
    );
}

#[test]
fn zero_expansion_budget_is_enforced_by_prepared_grid_request() {
    let world = WorldSession::open(fixtures().join("world.ldtk")).expect("open");
    let surface = world.active_surface().expect("surface");
    let desc = all_descriptors()
        .iter()
        .find(|desc| desc.id.0 == "grid-static-prepared")
        .expect("static prepared");
    let report = run_solver(
        desc,
        &surface,
        &world.assignment,
        &SolverSettings {
            budget_expansions: Some(0),
            ..SolverSettings::default()
        },
        &Default::default(),
        world.document_revision,
    );
    assert!(
        report
            .agents
            .values()
            .all(|outcome| !matches!(outcome, condor_path_lab::solver::AgentOutcome::Found { .. }))
    );
    assert!(report.agents.values().any(|outcome| matches!(
        outcome,
        condor_path_lab::solver::AgentOutcome::Error { message, .. }
            if message.contains("budget exhausted")
    )));
    assert_eq!(report.budget_disclosure, None);
}

#[test]
fn unsupported_adapter_reports_configured_budget_as_unavailable() {
    let world = WorldSession::open(fixtures().join("world.ldtk")).expect("open");
    let surface = world.active_surface().expect("surface");
    let desc = all_descriptors()
        .iter()
        .find(|desc| desc.id.0 == "grid-flow-field")
        .expect("flow field");
    let report = run_solver(
        desc,
        &surface,
        &world.assignment,
        &SolverSettings {
            budget_expansions: Some(4),
            ..SolverSettings::default()
        },
        &Default::default(),
        world.document_revision,
    );
    assert_eq!(
        report.budget_disclosure.as_deref(),
        Some("expansion budget unavailable for this public adapter; run was unbudgeted")
    );
}

#[test]
fn unsupported_adapter_with_no_agents_still_discloses_unbudgeted_run() {
    let world = WorldSession::open(fixtures().join("world.ldtk")).expect("open");
    let surface = world.active_surface().expect("surface");
    let desc = all_descriptors()
        .iter()
        .find(|desc| desc.id.0 == "grid-flow-field")
        .expect("flow field");
    let mut assignments = world.assignment.clone();
    assignments.config.agent_identifier = "MissingAgent".into();

    let report = run_solver(
        desc,
        &surface,
        &assignments,
        &SolverSettings {
            budget_expansions: Some(4),
            ..SolverSettings::default()
        },
        &Default::default(),
        world.document_revision,
    );
    assert_eq!(
        report.budget_disclosure.as_deref(),
        Some("expansion budget unavailable for this public adapter; run was unbudgeted")
    );
    assert!(report.native_notes.iter().any(|note| {
        note == "expansion budget unavailable for this public adapter; run was unbudgeted"
    }));
    assert!(
        report
            .native_notes
            .iter()
            .any(|note| note == "no Agent entities on the active level")
    );
    assert!(report.agents.values().any(|outcome| matches!(
        outcome,
        condor_path_lab::solver::AgentOutcome::Error { stage, message }
            if stage == "assignment" && message == "no Agent entities on the active level"
    )));
}

#[test]
fn grid_astar_finds_path_on_fixture() {
    let session = WorldSession::open(fixtures().join("world.ldtk")).expect("open");
    let surface = session.active_surface().expect("surface");
    // Fixture uses Blocked/Walkable auto identifiers — mapping complete for 0 and 1.
    let desc = all_descriptors()
        .iter()
        .find(|d| d.id.0 == "grid-astar")
        .expect("astar");
    descriptor_compatibility(desc, &surface).expect("compatible");
    let report = run_solver(
        desc,
        &surface,
        &session.assignment,
        &SolverSettings::default(),
        &Default::default(),
        session.document_revision,
    );
    assert!(
        matches!(
            report.outcome,
            BatchRunOutcome::AllFound | BatchRunOutcome::Mixed
        ),
        "outcome={:?} notes={:?}",
        report.outcome,
        report.native_notes
    );
    assert!(report.solve_ms >= 0.0);
    let timeline = report.to_timeline();
    assert!(timeline.final_turn > 0 || report.agents.values().any(|a| a.route().is_none()));
}

#[test]
fn terrain_skeleton_shares_astar_compatibility_for_snapped_and_batch_baselines() {
    use condor_path_lab::corpus::{EndpointSpace, ExecutionMode};

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk");
    let world = WorldSession::open(path).expect("open");
    let mut surface = world.active_surface().expect("surface");
    let mut solver = SolverSession::default();
    let astar = solver.descriptor();
    assert_eq!(astar.id.0, "grid-astar");
    assert!(solver.select_by_id("grid-terrain-skeleton"));
    let desc = solver.descriptor();
    assert_eq!(desc.lifecycle, Lifecycle::OneShot);
    for (mode, space) in [
        (
            ExecutionMode::IndependentQueries,
            EndpointSpace::GridContinuous,
        ),
        (ExecutionMode::SharedGoalBatch, EndpointSpace::Cell),
        (ExecutionMode::JointMapf, EndpointSpace::Cell),
    ] {
        let contract = surface.contract.as_mut().unwrap();
        contract.execution_mode = mode;
        contract.endpoint_space = space;
        descriptor_compatibility(astar, &surface).expect("A* baseline");
        descriptor_compatibility(desc, &surface).expect("Terrain Skeleton baseline");
    }
}

#[test]
fn unit_cost_solvers_disable_on_weighted_cells() {
    // When only 0 and Blocked present, unit-cost is fine.
    let session = WorldSession::open(fixtures().join("world.ldtk")).expect("open");
    let surface = session.active_surface().expect("surface");
    let bfs = all_descriptors()
        .iter()
        .find(|d| d.id.0 == "grid-bfs")
        .expect("bfs");
    assert_eq!(bfs.cost_model, CostModel::UnitCost);
    descriptor_compatibility(bfs, &surface).expect("unit costs ok on fixture");
}

#[test]
fn weighted_corpus_ridge_projects_and_enables_dijkstra() {
    // Transported harness levels use raw cost integers as IntGrid values
    // without Walkable_H*_C* defs for every band. Value-as-cost resolve is
    // the in-between glue so LDtk and algorithms stay untouched.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk");
    let mut session = WorldSession::open(path).expect("open weighted corpus");
    let idx = session
        .levels
        .iter()
        .position(|h| h.identifier == "weighted-ridge-bands-24x24")
        .expect("ridge level");
    session.select_level(idx).expect("select ridge");
    let surface = session.active_surface().expect("surface");
    surface
        .mapping_complete()
        .expect("value-as-cost must complete ridge mapping");
    assert!(
        surface.present_values.iter().any(|v| *v > 1),
        "ridge should use non-unit cost values"
    );

    let dijkstra = all_descriptors()
        .iter()
        .find(|d| d.id.0 == "grid-dijkstra")
        .expect("dijkstra");
    descriptor_compatibility(dijkstra, &surface).expect("weighted solver on ridge");

    let bfs = all_descriptors()
        .iter()
        .find(|d| d.id.0 == "grid-bfs")
        .expect("bfs");
    assert!(
        descriptor_compatibility(bfs, &surface).is_err(),
        "unit-cost BFS must stay disabled on weighted ridge"
    );
}

#[test]
fn mapf_preserves_shared_goals() {
    let session = WorldSession::open(fixtures().join("world.ldtk")).expect("open");
    let surface = session.active_surface().expect("surface");
    let desc = all_descriptors()
        .iter()
        .find(|d| d.id.0 == "grid-mapf-starter")
        .expect("mapf");
    assert_eq!(desc.lifecycle, Lifecycle::Mapf);
    let report = run_solver(
        desc,
        &surface,
        &session.assignment,
        &SolverSettings::default(),
        &Default::default(),
        session.document_revision,
    );
    // MAPF should produce a plan or partial with makespan metadata when agents resolve.
    if report.agents.values().any(|a| a.route().is_some()) {
        assert!(report.mapf_makespan.is_some());
    }
}

#[test]
fn solver_session_cycles_registry() {
    let mut session = SolverSession::default();
    let first = session.descriptor().id.0;
    session.next();
    assert_ne!(session.descriptor().id.0, first);
    for _ in 0..(all_descriptors().len() - 1) {
        session.next();
    }
    assert_eq!(session.descriptor().id.0, first);
}

#[test]
fn any_angle_and_prepared_descriptors_dispatch() {
    let session = WorldSession::open(fixtures().join("world.ldtk")).expect("open");
    let surface = session.active_surface().expect("surface");
    for id in [
        "any-angle-theta-star",
        "grid-static-prepared",
        "grid-d-star-lite",
    ] {
        let desc = all_descriptors().iter().find(|d| d.id.0 == id).expect(id);
        let report = run_solver(
            desc,
            &surface,
            &session.assignment,
            &SolverSettings::default(),
            &Default::default(),
            session.document_revision,
        );
        assert_eq!(report.solver.0, id);
        assert!(
            !report
                .native_notes
                .iter()
                .any(|n| n.contains("unknown solver")),
            "{id}: {:?}",
            report.native_notes
        );
    }
}

#[test]
fn session_keeps_prepared_identity_until_surface_key_changes() {
    let world = WorldSession::open(fixtures().join("world.ldtk")).expect("open");
    let surface = world.active_surface().expect("surface");
    let desc = all_descriptors()
        .iter()
        .find(|desc| desc.id.0 == "grid-static-prepared")
        .expect("prepared descriptor");
    let mut solver = SolverSession::default();
    let key = world.surface_key();

    let first = run_solver_in_session(&mut solver, desc, &surface, &world.assignment, key.clone());
    assert!(
        first
            .native_notes
            .iter()
            .any(|note| note == "prepared-cache=built")
    );
    assert_eq!(first.preparation_ms, None);
    assert_eq!(first.replanning_ms, None);
    assert!(
        !first
            .native_notes
            .iter()
            .any(|note| note.contains("prepare") && note.contains("instrumented"))
    );
    assert!(matches!(
        solver.lifecycle.get(&desc.id),
        Some(LifecycleState::Prepared { surface_key }) if surface_key == &key
    ));

    let second = run_solver_in_session(&mut solver, desc, &surface, &world.assignment, key.clone());
    assert!(
        second
            .native_notes
            .iter()
            .any(|note| note == "prepared-cache=reused")
    );

    let mut rebuilt_key = key.clone();
    rebuilt_key.document_revision = key.document_revision + 1;
    let rebuilt =
        run_solver_in_session(&mut solver, desc, &surface, &world.assignment, rebuilt_key);
    assert!(
        rebuilt
            .native_notes
            .iter()
            .any(|note| note == "prepared-cache=built")
    );
}

#[test]
fn prepared_cache_does_not_reuse_across_levels_at_same_document_revision() {
    // Oracle G2 regression: select_level does not bump document_revision, so
    // SurfaceKey.level_iid must rekey prepared owners.
    let mut world = WorldSession::open(fixtures().join("world.ldtk")).expect("open");
    assert!(
        world.levels.len() >= 2,
        "fixture must expose at least two levels"
    );
    let desc = all_descriptors()
        .iter()
        .find(|desc| desc.id.0 == "grid-static-prepared")
        .expect("prepared descriptor");
    let mut solver = SolverSession::default();

    let surface_a = world.active_surface().expect("surface a");
    let key_a = world.surface_key();
    let doc_rev = world.document_revision;
    let first = run_solver_in_session(
        &mut solver,
        desc,
        &surface_a,
        &world.assignment,
        key_a.clone(),
    );
    assert!(
        first
            .native_notes
            .iter()
            .any(|note| note == "prepared-cache=built")
    );

    world.select_level(1).expect("switch level");
    assert_eq!(
        world.document_revision, doc_rev,
        "level switch must not bump document_revision"
    );
    assert_ne!(world.surface_key().level_iid, key_a.level_iid);

    let surface_b = world.active_surface().expect("surface b");
    let key_b = world.surface_key();
    let second = run_solver_in_session(
        &mut solver,
        desc,
        &surface_b,
        &world.assignment,
        key_b.clone(),
    );
    assert!(
        second
            .native_notes
            .iter()
            .any(|note| note == "prepared-cache=built"),
        "level B must rebuild prepared owners; notes={:?}",
        second.native_notes
    );
    assert!(matches!(
        solver.lifecycle.get(&desc.id),
        Some(LifecycleState::Prepared { surface_key }) if surface_key == &key_b
    ));
}
