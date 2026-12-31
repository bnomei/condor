//! Navmesh routing, walkability and waypoint cache behavior on hand-built meshes.

use condor_navmesh::{
    ChannelSearch, Navmesh, NavmeshCell, NavmeshPathfinder, NavmeshPortal, NavmeshQuery, Point2,
    Polyanya, PolyanyaBuilder, PreparedNavmesh, PreparedNavmeshBuilder,
    StaticPreparedNavmeshBuilder, TAStar, TRAStarBuilder, TRAStarPortalTransitionCacheBuilder,
    TRAStarWaypointDatabaseAdaptiveLruBuilder, TRAStarWaypointDatabaseCostAwareEvictionBuilder,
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
        Polyanya.search(&reachable, invalid),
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
        Polyanya.search(&disconnected, no_path),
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
    assert!(PolyanyaBuilder.preprocess(&invalid).is_err());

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
fn prepared_polyanya_preserves_cell_order_connectivity_and_query_budgets() {
    use condor_core::SearchBudget;

    let (mesh, query) = three_cell_turn_mesh();
    let p = Point2::new;
    let mut cells = mesh.cells().to_vec();
    cells.push(NavmeshCell::new(
        "thin",
        vec![p(9., 0.), p(10., 0.), p(10., 0.0001), p(9., 0.0001)],
    ));
    let mesh = Navmesh::new(cells, mesh.portals().to_vec());
    let map = PolyanyaBuilder.preprocess(&mesh).unwrap();
    assert!(map.cells_connected(0, 2));
    assert!(!map.cells_connected(0, 3));
    assert!(!map.cells_connected(4, 4));
    let corner = p(4., 4.);
    let near = p(10.000001, 0.00005);
    assert_eq!(map.locate_cells(corner), vec![0, 1, 2]);
    assert_eq!(map.locate_point(corner), Some(0));
    assert_eq!(map.locate_cells(near), vec![3]);
    for start in [query.start, corner, near, p(-1., 0.)] {
        for goal in [query.goal, corner, near, p(11., 0.)] {
            let request = NavmeshQuery::new(start, goal);
            assert_eq!(map.query(request), mesh.query(request));
            for limit in [0, 1, 2, 16] {
                let q = request.with_budget(SearchBudget::max_expansions(limit));
                assert_eq!(map.search(q), Polyanya.search(&mesh, q));
            }
        }
    }
}

#[test]
fn polyanya_prices_routes_from_every_overlapping_endpoint_cell() {
    let (mesh, query) = two_cell_mesh();
    let mut cells = mesh.cells().to_vec();
    cells.push(NavmeshCell::new(
        "second-left",
        cells[0].vertices().to_vec(),
    ));
    let narrow = NavmeshPortal {
        end: Point2::new(1.0, 0.25),
        ..mesh.portals()[0]
    };
    let wide = NavmeshPortal {
        left_cell: 2,
        ..mesh.portals()[0]
    };
    let mesh = Navmesh::new(cells, vec![narrow, wide]);
    mesh.validate().unwrap();
    let prepared = PolyanyaBuilder.preprocess(&mesh).unwrap();
    for query in [query, NavmeshQuery::new(query.goal, query.start)] {
        let result = Polyanya.search(&mesh, query).unwrap();
        assert_eq!(prepared.search(query).unwrap(), result);
        assert_eq!(result.path().unwrap().points(), &[query.start, query.goal]);
    }
}

#[test]
fn polyanya_crosses_a_shared_corner_only_when_both_portals_reach_it() {
    let (mesh, query) = three_cell_turn_mesh();
    let corner = Point2::new(4.0, 4.0);
    let direct = [query.start, corner, query.goal];
    assert!(!mesh.segment_is_walkable(query.start, query.goal));
    assert!(mesh.path_is_walkable(&direct));
    let result = Polyanya.search(&mesh, query).unwrap();
    assert_eq!(result.path().unwrap().points(), &direct);

    let mut portals = mesh.portals().to_vec();
    portals[1].start.x += 0.5;
    let closed = Navmesh::new(mesh.cells().to_vec(), portals);
    assert!(!closed.path_is_walkable(&direct));
    let detour = Polyanya.search(&closed, query).unwrap();
    assert!(detour.path().unwrap().cost() > query.start.distance_to(query.goal));
}

#[test]
fn polyanya_keeps_the_wall_between_two_openings() {
    let (mesh, _) = two_cell_mesh();
    let lower = NavmeshPortal {
        start: Point2::new(1.0, 0.125),
        end: Point2::new(1.0, 0.375),
        ..mesh.portals()[0]
    };
    let upper = NavmeshPortal {
        start: Point2::new(1.0, 0.875),
        end: Point2::new(1.0, 0.625),
        ..lower
    };
    // Duplicate openings also exercise the large-mesh adjacency index.
    let repeated = [lower, upper].repeat(10);
    for portals in [vec![lower, upper], vec![upper, lower], repeated] {
        let mesh = Navmesh::new(mesh.cells().to_vec(), portals);
        mesh.validate().unwrap();
        let prepared = PolyanyaBuilder.preprocess(&mesh).unwrap();
        assert_eq!(prepared.portal_between(1, 0), Some(mesh.portals()[0]));
        for (from, to) in [(0.25, 1.75), (1.75, 0.25)] {
            for (y, corner) in [(0.4375, lower.end), (0.5625, upper.end)] {
                let start = Point2::new(from, y);
                let goal = Point2::new(to, y);
                assert!(!mesh.segment_is_walkable(start, goal));
                let query = NavmeshQuery::new(start, goal);
                let result = Polyanya.search(&mesh, query).unwrap();
                assert_eq!(prepared.search(query).unwrap(), result);
                let path = result.path().expect("either opening provides a route");
                assert_eq!(path.points(), &[start, corner, goal]);
                assert!(mesh.path_is_walkable(path.points()));
            }
        }
    }
}

#[test]
fn polyanya_charges_the_start_and_goal_interval_against_the_budget() {
    use condor_core::{BudgetExhausted, SearchBudget};
    use condor_navmesh::NavmeshSearchError;

    let (mesh, query) = two_cell_mesh();
    let search = |budget| Polyanya.search(&mesh, query.with_budget(budget));
    for limit in [0, 1] {
        assert_eq!(
            search(SearchBudget::max_expansions(limit)).unwrap_err(),
            NavmeshSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit,
                expansions: limit
            })
        );
    }
    let result = search(SearchBudget::max_expansions(2)).unwrap();
    assert!(result.is_found());
    assert_eq!(result.stats().visited_nodes, 2);
    assert!(matches!(
        search(SearchBudget::max_duration(std::time::Duration::ZERO)),
        Err(NavmeshSearchError::BudgetExhausted(
            BudgetExhausted::Duration { .. }
        ))
    ));
}

#[test]
fn polyanya_preserves_portals_smaller_than_one_f32_step() {
    let p = |x, y| Point2::new(1.0e6 + x, y);
    let cell = |id, a, b| NavmeshCell::new(id, vec![p(a, 0.0), p(b, 0.0), p(b, 1.0), p(a, 1.0)]);
    let corner = p(0.01, 0.4);
    let mesh = Navmesh::new(
        vec![cell("a", 0.0, 0.01), cell("b", 0.01, 0.02)],
        vec![NavmeshPortal {
            left_cell: 0,
            right_cell: 1,
            start: p(0.01, 0.2),
            end: corner,
        }],
    );
    mesh.validate().unwrap();
    let start = p(0.005, 0.5);
    let goal = p(0.015, 0.5);
    let result = Polyanya
        .search(&mesh, NavmeshQuery::new(start, goal))
        .unwrap();
    assert_eq!(result.path().unwrap().points(), &[start, corner, goal]);
}

#[test]
fn polyanya_checks_partial_portals_against_their_slanted_cell_edges() {
    for scale in [1.0, 100_000.0] {
        let p = |x: f64, y: f64| Point2::new((x + y / 4.0) * scale, (y - x / 4.0) * scale);
        let cells = (0..3)
            .map(|i| {
                let x = f64::from(i);
                let mut ring = vec![p(x, 0.), p(x, 1.), p(x + 1., 1.), p(x + 1., 0.)];
                if i < 2 {
                    ring.reverse();
                }
                NavmeshCell::new(i.to_string(), ring)
            })
            .collect();
        let mesh = Navmesh::new(
            cells,
            vec![
                NavmeshPortal {
                    left_cell: 0,
                    right_cell: 1,
                    start: p(1., 0.),
                    end: p(1., 0.6875),
                },
                NavmeshPortal {
                    left_cell: 1,
                    right_cell: 2,
                    start: p(2., 0.4375),
                    end: p(2., 0.5),
                },
            ],
        );
        mesh.validate().unwrap();
        let query = NavmeshQuery::new(p(0.8, 0.58), p(2.75, 0.17));
        let result = Polyanya.search(&mesh, query).unwrap();
        let prepared = PolyanyaBuilder.preprocess(&mesh).unwrap();
        assert_eq!(prepared.search(query).unwrap(), result);
        let reverse = NavmeshQuery::new(query.goal, query.start);
        assert_eq!(prepared.search(reverse), Polyanya.search(&mesh, reverse));
        // At large scales, rounding the crossing against just the opening
        // can admit a route the cell-edge predicate rejects.
        if let Some(path) = result.path() {
            assert!(mesh.path_is_walkable(path.points()));
        } else {
            assert!(!mesh.path_is_walkable(&[query.start, mesh.portals()[1].start, query.goal]));
        }
    }
}

#[test]
fn connected_routes_survive_coordinates_in_the_thousands() {
    let p = Point2::new;
    let mesh = Navmesh::new(
        vec![
            NavmeshCell::new("lower", vec![p(0., 0.), p(5000., 0.), p(5000., 5000.)]),
            NavmeshCell::new("upper", vec![p(0., 0.), p(5000., 5000.), p(0., 5000.)]),
            NavmeshCell::new(
                "top",
                vec![
                    p(0., 5000.),
                    p(5000., 5000.),
                    p(5000., 10000.),
                    p(0., 10000.),
                ],
            ),
        ],
        vec![
            NavmeshPortal {
                left_cell: 0,
                right_cell: 1,
                start: p(0., 0.),
                end: p(5000., 5000.),
            },
            NavmeshPortal {
                left_cell: 1,
                right_cell: 2,
                start: p(1250., 5000.),
                end: p(3750., 5000.),
            },
        ],
    );
    let query = NavmeshQuery::new(p(3720.7525541807922, 1911.8518946245326), p(5000., 10000.));
    for solver in [&ChannelSearch as &dyn NavmeshPathfinder, &TAStar] {
        let result = solver.search(&mesh, query).expect("valid query");
        assert!(result.is_found(), "{} lost the route", solver.name());
    }
}

#[test]
fn a_start_on_the_wall_between_two_cells_keeps_its_route() {
    let p = Point2::new;
    let cell = |id: usize, x: f64, y: f64| {
        NavmeshCell::new(
            format!("c{id}"),
            vec![p(x, y), p(x + 1., y), p(x + 1., y + 1.), p(x, y + 1.)],
        )
    };
    // The upper-left cell contains the start but has no portals. Only the
    // upper-right cell connects to the goal through the two lower cells.
    let mut cells = vec![
        cell(0, 0., 1.),
        cell(1, 0., 0.),
        cell(2, 1., 0.),
        cell(3, 1., 1.),
    ];
    // Solvers index larger meshes, so add cells far away from the route.
    cells.extend((4..16).map(|id| cell(id, 100. + 2. * id as f64, 0.)));
    let mesh = Navmesh::new(
        cells,
        vec![
            NavmeshPortal {
                left_cell: 1,
                right_cell: 2,
                start: p(1., 0.),
                end: p(1., 1.),
            },
            NavmeshPortal {
                left_cell: 2,
                right_cell: 3,
                start: p(1., 1.),
                end: p(2., 1.),
            },
        ],
    );
    // Within tolerance of both top cells, but not exactly on their shared edge.
    let query = NavmeshQuery::new(p(1. - 1e-10, 2.), p(0.5, 0.));
    for solver in [&ChannelSearch as &dyn NavmeshPathfinder, &TAStar, &Polyanya] {
        let result = solver.search(&mesh, query).expect("valid query");
        assert!(result.is_found(), "{} lost the route", solver.name());
    }
    let tra_star = TRAStarBuilder.preprocess(&mesh).expect("valid mesh");
    assert!(tra_star.search(query).expect("valid query").is_found());
    let polyanya = PolyanyaBuilder.preprocess(&mesh).expect("valid mesh");
    assert!(polyanya.search(query).expect("valid query").is_found());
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
