//! Fixture-free smoke surface for the navmesh owner crate.

use condor_navmesh::{
    ChannelSearch, Navmesh, NavmeshCell, NavmeshPathfinder, NavmeshPortal, NavmeshQuery, Point2,
    Polyanya, PreparedNavmesh, PreparedNavmeshBuilder, StaticPreparedNavmeshBuilder, TAStar,
    TRAStarBuilder, TRAStarPortalTransitionCacheBuilder, TRAStarWaypointDatabaseAdaptiveLruBuilder,
    TRAStarWaypointDatabaseCostAwareEvictionBuilder,
    TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder,
    TRAStarWaypointDatabaseFixedDemotionRuleBuilder,
    TRAStarWaypointDatabaseFixedPromotionRuleBuilder, TRAStarWaypointDatabaseLazyQueryBuilder,
    TRAStarWaypointDatabasePolicyProfile, TRAStarWaypointDatabasePolicyProfileBuilder,
    TRAStarWaypointDatabaseStaticBuilder, TRAStarWaypointDatabaseTwoTierLruBuilder,
};

#[test]
fn owner_package_exposes_validated_navmesh_querying() {
    let (mesh, query) = two_cell_mesh();
    mesh.validate().expect("valid test mesh");
    assert!(mesh.query(query).is_connected());
}

#[test]
fn owner_algorithms_search_the_same_fixture_free_mesh() {
    let (mesh, query) = two_cell_mesh();
    assert!(
        ChannelSearch
            .search(&mesh, query)
            .expect("valid channel search")
            .is_found()
    );
    assert!(
        TAStar
            .search(&mesh, query)
            .expect("valid ta-star search")
            .is_found()
    );

    let prepared = TRAStarBuilder
        .preprocess(&mesh)
        .expect("valid prepared mesh");
    assert!(
        prepared
            .search(query)
            .expect("valid prepared search")
            .is_found()
    );
}

#[test]
fn source_algorithms_preserve_invalid_and_disconnected_semantics() {
    let (reachable, query) = two_cell_mesh();
    let invalid = NavmeshQuery::new(Point2::new(-1.0, -1.0), query.goal);
    let disconnected = disconnected_mesh();
    let no_path = NavmeshQuery::new(Point2::new(0.5, 0.5), Point2::new(3.5, 0.5));

    for result in [
        ChannelSearch.search(&reachable, invalid),
        TAStar.search(&reachable, invalid),
    ] {
        assert!(
            result
                .expect_err("outside start must fail")
                .to_string()
                .contains("start")
        );
    }
    for result in [
        ChannelSearch.search(&disconnected, no_path),
        TAStar.search(&disconnected, no_path),
    ] {
        assert!(matches!(
            result.expect("disconnected query is valid"),
            condor_navmesh::SearchOutcome::NoPath { .. }
        ));
    }

    let prepared = TRAStarBuilder
        .preprocess(&reachable)
        .expect("valid prepared mesh");
    assert!(prepared.search(invalid).is_err());
    let disconnected_prepared = TRAStarBuilder
        .preprocess(&disconnected)
        .expect("valid disconnected mesh");
    assert!(matches!(
        disconnected_prepared
            .search(no_path)
            .expect("classification query"),
        condor_navmesh::SearchOutcome::NoPath { .. }
    ));
}

#[test]
fn source_geometry_validation_ignores_bad_neighbors_and_uses_overlap_cells() {
    let (mesh, query) = two_cell_mesh();
    let malformed = Navmesh::new(
        mesh.cells().to_vec(),
        vec![
            mesh.portals()[0],
            NavmeshPortal {
                left_cell: 0,
                right_cell: 99,
                start: Point2::new(1.0, 0.0),
                end: Point2::new(1.0, 1.0),
            },
        ],
    );
    assert!(
        ChannelSearch
            .search(&malformed, query)
            .expect("query result")
            .is_found()
    );
    assert!(
        TAStar
            .search(&malformed, query)
            .expect("query result")
            .is_found()
    );

    let overlapping = Navmesh::new(
        vec![
            mesh.cells()[0].clone(),
            mesh.cells()[0].clone(),
            mesh.cells()[1].clone(),
        ],
        vec![NavmeshPortal {
            left_cell: 1,
            right_cell: 2,
            start: Point2::new(1.0, 0.0),
            end: Point2::new(1.0, 1.0),
        }],
    );
    assert!(
        ChannelSearch
            .search(&overlapping, query)
            .expect("query result")
            .is_found()
    );
    assert!(
        TAStar
            .search(&overlapping, query)
            .expect("query result")
            .is_found()
    );

    let invalid_portal = Navmesh::new(
        mesh.cells().to_vec(),
        vec![NavmeshPortal {
            left_cell: 0,
            right_cell: 1,
            start: Point2::new(1.0, 0.25),
            end: Point2::new(1.5, 0.75),
        }],
    );
    assert!(invalid_portal.validate().is_err());

    let point = Point2::new(0.5, 0.5);
    assert!(mesh.segment_is_walkable(point, point));
    assert!(mesh.path_is_walkable(&[point, point]));
}

#[test]
fn segment_can_enter_and_leave_an_overlap_through_different_cells() {
    let (mesh, _) = three_cell_turn_mesh();
    let mut cells = mesh.cells().to_vec();
    cells.push(NavmeshCell::new("overlap", cells[1].vertices().to_vec()));
    let mut portals = mesh.portals().to_vec();
    portals[1].left_cell = 3;
    let overlap = Navmesh::new(cells, portals);
    overlap.validate().expect("valid overlapping middle cells");

    let start = Point2::new(2.0, 1.0);
    let goal = Point2::new(7.0, 6.0);
    assert!(overlap.segment_is_walkable(start, goal));
    assert!(overlap.segment_is_walkable(goal, start));
    let blocked = Navmesh::new(overlap.cells().to_vec(), vec![overlap.portals()[0]]);
    assert!(!blocked.segment_is_walkable(start, goal));
}

#[test]
fn source_prepared_runtime_matches_raw_query_and_rejects_invalid_meshes() {
    let invalid = Navmesh::new(
        vec![NavmeshCell::new(
            "degenerate",
            vec![Point2::new(0.0, 0.0), Point2::new(1.0, 0.0)],
        )],
        Vec::new(),
    );
    assert!(StaticPreparedNavmeshBuilder.preprocess(&invalid).is_err());

    let (mesh, query) = three_cell_turn_mesh();
    let prepared = StaticPreparedNavmeshBuilder
        .preprocess(&mesh)
        .expect("valid prepared mesh");
    assert_eq!(prepared.query(query), mesh.query(query));
    assert!(
        prepared
            .neighbors(0)
            .expect("cell zero neighbors")
            .contains(&1)
    );
    assert!(prepared.portal_between(0, 1).is_some());
}

#[test]
fn source_corridor_and_funnel_semantics_are_fixture_free() {
    use condor_navmesh::navmesh::{corridor::NavmeshCorridor, funnel::pull_string};

    let (mesh, query) = three_cell_turn_mesh();
    let corridor = NavmeshCorridor::from_cells(&mesh, query.start, query.goal, &[0, 1, 2])
        .expect("connected cell chain");
    assert_eq!(corridor.portals.len(), 2);
    let path = pull_string(
        &mesh,
        &corridor,
        vec![Point2::new(4.0, 2.0), Point2::new(6.0, 4.0)],
    );
    assert_eq!(path.first(), Some(&query.start));
    assert_eq!(path.last(), Some(&query.goal));
    assert!(mesh.path_is_walkable(&path));
}

#[test]
fn source_portal_transition_cache_matches_base_tra_star() {
    let (mesh, query) = three_cell_turn_mesh();
    let base = TRAStarBuilder.preprocess(&mesh).expect("base preprocess");
    let cached = TRAStarPortalTransitionCacheBuilder
        .preprocess(&mesh)
        .expect("cache preprocess");
    assert_eq!(cached.prepared_tra_star(), &base);
    assert!(cached.portal_transition_count() > 0);
    assert_eq!(cached.search(query), base.search(query));
}

#[test]
fn source_waypoint_builders_match_base_tra_star() {
    let (mesh, query) = three_cell_turn_mesh();
    let base = TRAStarBuilder.preprocess(&mesh).expect("base preprocess");

    let static_map = TRAStarWaypointDatabaseStaticBuilder
        .preprocess(&mesh)
        .expect("static");
    assert_eq!(static_map.prepared_tra_star(), &base);
    assert!(static_map.waypoint_entry_count() > 0);
    assert_eq!(static_map.search(query), base.search(query));

    let lazy = TRAStarWaypointDatabaseLazyQueryBuilder
        .preprocess(&mesh)
        .expect("lazy");
    assert_eq!(lazy.prepared_tra_star(), &base);
    assert_eq!(lazy.search(query), base.search(query));

    let adaptive = TRAStarWaypointDatabaseAdaptiveLruBuilder
        .preprocess(&mesh)
        .expect("adaptive");
    assert_eq!(adaptive.prepared_tra_star(), &base);
    assert_eq!(adaptive.search(query), base.search(query));

    let two_tier = TRAStarWaypointDatabaseTwoTierLruBuilder
        .preprocess(&mesh)
        .expect("two tier");
    assert_eq!(two_tier.prepared_tra_star(), &base);
    assert_eq!(two_tier.search(query), base.search(query));

    let cost_aware = TRAStarWaypointDatabaseCostAwareEvictionBuilder
        .preprocess(&mesh)
        .expect("cost aware");
    assert_eq!(cost_aware.prepared_tra_star(), &base);
    assert_eq!(cost_aware.search(query), base.search(query));
}

#[test]
fn source_waypoint_fixed_policies_preserve_threshold_and_promotion_semantics() {
    let (wide, query) = three_cell_turn_mesh();
    let (narrow, narrow_query) = two_cell_mesh();

    let threshold = TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
        .preprocess(&wide)
        .expect("threshold preprocess");
    assert_eq!(threshold.admission_cost_threshold(), 2.5);
    assert!(threshold.search(query).expect("wide result").is_found());
    let narrow_threshold = TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
        .preprocess(&narrow)
        .expect("narrow preprocess");
    assert!(
        narrow_threshold
            .search(narrow_query)
            .expect("narrow result")
            .is_found()
    );

    let promotion = TRAStarWaypointDatabaseFixedPromotionRuleBuilder
        .preprocess(&wide)
        .expect("promotion preprocess");
    assert_eq!(promotion.promotion_hits_required(), 2);
    assert!(promotion.search(query).expect("first hit").is_found());
    assert!(promotion.retained_waypoint_count() > 0);
    for _ in 0..3 {
        assert!(promotion.search(query).expect("repeat hit").is_found());
    }
    assert!(promotion.retained_protected_count() > 0);

    let demotion = TRAStarWaypointDatabaseFixedDemotionRuleBuilder
        .preprocess(&wide)
        .expect("demotion preprocess");
    assert_eq!(demotion.admission_cost_threshold(), 2.5);
    assert_eq!(demotion.promotion_hits_required(), 2);
    assert!(demotion.search(query).expect("demotion query").is_found());

    let profile = TRAStarWaypointDatabasePolicyProfileBuilder::default()
        .preprocess(&wide)
        .expect("profile preprocess");
    assert_eq!(
        profile.policy_profile(),
        TRAStarWaypointDatabasePolicyProfile::V1
    );
    assert_eq!(profile.admission_cost_threshold(), 2.5);
    assert_eq!(profile.promotion_hits_required(), 2);
    assert!(profile.search(query).expect("profile query").is_found());
}

#[test]
fn source_fixed_admission_distinguishes_narrow_and_wide_portals() {
    let (narrow, narrow_query) = two_cell_mesh();
    let (wide, wide_query) = three_cell_turn_mesh();
    let narrow = TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
        .preprocess(&narrow)
        .expect("narrow preprocess");
    let wide = TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
        .preprocess(&wide)
        .expect("wide preprocess");

    for _ in 0..3 {
        assert!(
            narrow
                .search(narrow_query)
                .expect("narrow search")
                .is_found()
        );
        assert!(wide.search(wide_query).expect("wide search").is_found());
    }

    assert_eq!(narrow.retained_waypoint_count(), 0);
    assert!(wide.retained_waypoint_count() > 0);
    assert!(wide.retained_waypoint_count() <= wide.eviction_capacity());
    assert!(wide.retained_protected_count() <= wide.protected_segment_capacity());
    assert_eq!(
        wide.retained_waypoint_count(),
        wide.retained_probation_count() + wide.retained_protected_count()
    );
}

#[test]
fn source_fixed_promotion_moves_wide_portals_from_probation_to_protected() {
    let (mesh, query) = three_cell_turn_mesh();
    let promotion = TRAStarWaypointDatabaseFixedPromotionRuleBuilder
        .preprocess(&mesh)
        .expect("promotion preprocess");

    assert!(promotion.search(query).expect("first search").is_found());
    let retained = promotion.retained_waypoint_count();
    assert!(retained > 0);
    assert_eq!(promotion.retained_probation_count(), retained);
    assert_eq!(promotion.retained_protected_count(), 0);

    assert!(promotion.search(query).expect("second search").is_found());
    assert_eq!(promotion.retained_probation_count(), retained);
    assert_eq!(promotion.retained_protected_count(), 0);

    assert!(promotion.search(query).expect("third search").is_found());
    assert_eq!(promotion.retained_probation_count(), 0);
    assert_eq!(promotion.retained_protected_count(), retained);
    assert!(promotion.retained_waypoint_count() <= promotion.eviction_capacity());
    assert!(promotion.retained_protected_count() <= promotion.protected_segment_capacity());
}

#[test]
fn source_policy_profile_matches_fixed_demotion_retention() {
    let (mesh, query) = three_cell_turn_mesh();
    let demotion = TRAStarWaypointDatabaseFixedDemotionRuleBuilder
        .preprocess(&mesh)
        .expect("demotion preprocess");
    let profile = TRAStarWaypointDatabasePolicyProfileBuilder::default()
        .preprocess(&mesh)
        .expect("profile preprocess");

    for _ in 0..3 {
        assert!(demotion.search(query).expect("demotion search").is_found());
        assert!(profile.search(query).expect("profile search").is_found());
    }

    assert_eq!(
        profile.retained_waypoint_count(),
        demotion.retained_waypoint_count()
    );
    assert_eq!(
        profile.retained_probation_count(),
        demotion.retained_probation_count()
    );
    assert_eq!(
        profile.retained_protected_count(),
        demotion.retained_protected_count()
    );
}

#[test]
fn source_adaptive_waypoint_caches_retain_after_repeated_queries() {
    let (mesh, query) = three_cell_turn_mesh();
    let adaptive = TRAStarWaypointDatabaseAdaptiveLruBuilder
        .preprocess(&mesh)
        .expect("adaptive");
    assert_eq!(adaptive.retained_waypoint_count(), 0);
    assert!(adaptive.search(query).expect("first query").is_found());
    assert!(adaptive.retained_waypoint_count() > 0);
    assert!(adaptive.retained_waypoint_count() <= adaptive.lru_capacity());

    let two_tier = TRAStarWaypointDatabaseTwoTierLruBuilder
        .preprocess(&mesh)
        .expect("two tier");
    assert!(two_tier.search(query).expect("first query").is_found());
    assert!(two_tier.search(query).expect("second query").is_found());
    assert!(two_tier.retained_waypoint_count() > 0);
    assert!(two_tier.retained_waypoint_count() <= two_tier.lru_capacity());
    assert!(two_tier.retained_protected_count() <= two_tier.protected_segment_capacity());
    assert_eq!(
        two_tier.retained_waypoint_count(),
        two_tier.retained_probation_count() + two_tier.retained_protected_count()
    );

    let cost_aware = TRAStarWaypointDatabaseCostAwareEvictionBuilder
        .preprocess(&mesh)
        .expect("cost aware");
    assert!(cost_aware.search(query).expect("first query").is_found());
    assert!(cost_aware.retained_waypoint_count() > 0);
    assert!(cost_aware.retained_waypoint_count() <= cost_aware.eviction_capacity());
    assert!(cost_aware.retained_protected_count() <= cost_aware.protected_segment_capacity());
    assert_eq!(
        cost_aware.retained_waypoint_count(),
        cost_aware.retained_probation_count() + cost_aware.retained_protected_count()
    );
}

#[test]
fn source_polyanya_routes_the_same_fixture_free_mesh() {
    let (mesh, query) = two_cell_mesh();
    let result = Polyanya.search(&mesh, query).expect("valid polyanya query");
    let path = result.path().expect("polyanya should find a path");
    assert!(mesh.path_is_walkable(path.points()));
}

#[test]
fn source_adapter_preserves_its_f32_error_boundary() {
    use condor_navmesh::navmesh::adapter::{PolyanyaMeshAdapter, PolyanyaMeshAdapterError};
    use std::error::Error as _;

    let base = 1.0e6;
    let side = 0.01;
    let collapsed = Navmesh::new(
        vec![NavmeshCell::new(
            "far-tiny",
            vec![
                Point2::new(base, base),
                Point2::new(base + side, base),
                Point2::new(base + side, base + side),
                Point2::new(base, base + side),
            ],
        )],
        Vec::new(),
    );
    assert!(matches!(
        PolyanyaMeshAdapter::from_navmesh(&collapsed),
        Err(PolyanyaMeshAdapterError::DegenerateCell { cell_index: 0 })
    ));

    let error = PolyanyaMeshAdapterError::from(polyanya::MeshError::EmptyMesh);
    assert_eq!(
        error.to_string(),
        error.source().expect("source").to_string()
    );
}

#[test]
fn source_polyanya_propagates_precision_collapse_through_search() {
    use condor_navmesh::NavmeshSearchError;
    use condor_navmesh::navmesh::adapter::PolyanyaMeshAdapterError;
    use std::error::Error as _;

    let base = 1.0e6;
    let side = 0.01;
    let mesh = Navmesh::new(
        vec![NavmeshCell::new(
            "far-tiny",
            vec![
                Point2::new(base, base),
                Point2::new(base + side, base),
                Point2::new(base + side, base + side),
                Point2::new(base, base + side),
            ],
        )],
        Vec::new(),
    );
    mesh.validate().expect("f64 geometry stays valid");

    let error = Polyanya
        .search(
            &mesh,
            NavmeshQuery::new(
                Point2::new(base + 0.002, base + 0.002),
                Point2::new(base + 0.008, base + 0.008),
            ),
        )
        .expect_err("f32 precision collapse must be an adapter error");
    assert!(matches!(
        error,
        NavmeshSearchError::PolyanyaMeshAdapter {
            source: PolyanyaMeshAdapterError::DegenerateCell { cell_index: 0 }
        }
    ));
    assert!(error.source().is_some());
}

fn two_cell_mesh() -> (Navmesh, NavmeshQuery) {
    let mesh = Navmesh::new(
        vec![
            NavmeshCell::new(
                "left",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(1.0, 0.0),
                    Point2::new(1.0, 1.0),
                    Point2::new(0.0, 1.0),
                ],
            ),
            NavmeshCell::new(
                "right",
                vec![
                    Point2::new(1.0, 0.0),
                    Point2::new(2.0, 0.0),
                    Point2::new(2.0, 1.0),
                    Point2::new(1.0, 1.0),
                ],
            ),
        ],
        vec![NavmeshPortal {
            left_cell: 0,
            right_cell: 1,
            start: Point2::new(1.0, 0.0),
            end: Point2::new(1.0, 1.0),
        }],
    );
    let query = NavmeshQuery::new(Point2::new(0.5, 0.5), Point2::new(1.5, 0.5));
    (mesh, query)
}

fn disconnected_mesh() -> Navmesh {
    Navmesh::new(
        vec![
            NavmeshCell::new(
                "left",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(1.0, 0.0),
                    Point2::new(1.0, 1.0),
                    Point2::new(0.0, 1.0),
                ],
            ),
            NavmeshCell::new(
                "right",
                vec![
                    Point2::new(3.0, 0.0),
                    Point2::new(4.0, 0.0),
                    Point2::new(4.0, 1.0),
                    Point2::new(3.0, 1.0),
                ],
            ),
        ],
        Vec::new(),
    )
}

fn three_cell_turn_mesh() -> (Navmesh, NavmeshQuery) {
    let mesh = Navmesh::new(
        vec![
            NavmeshCell::new(
                "left",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(4.0, 0.0),
                    Point2::new(4.0, 4.0),
                    Point2::new(0.0, 4.0),
                ],
            ),
            NavmeshCell::new(
                "middle",
                vec![
                    Point2::new(4.0, 0.0),
                    Point2::new(8.0, 0.0),
                    Point2::new(8.0, 4.0),
                    Point2::new(4.0, 4.0),
                ],
            ),
            NavmeshCell::new(
                "top",
                vec![
                    Point2::new(4.0, 4.0),
                    Point2::new(8.0, 4.0),
                    Point2::new(8.0, 8.0),
                    Point2::new(4.0, 8.0),
                ],
            ),
        ],
        vec![
            NavmeshPortal {
                left_cell: 0,
                right_cell: 1,
                start: Point2::new(4.0, 0.0),
                end: Point2::new(4.0, 4.0),
            },
            NavmeshPortal {
                left_cell: 1,
                right_cell: 2,
                start: Point2::new(4.0, 4.0),
                end: Point2::new(8.0, 4.0),
            },
        ],
    );
    let query = NavmeshQuery::new(Point2::new(1.0, 1.0), Point2::new(7.0, 7.0));
    (mesh, query)
}
