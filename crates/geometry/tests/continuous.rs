//! Contact precision, route legality and budget regressions for polygonal search.

use condor_core::{BudgetExhausted, SearchBudget, SearchOutcome};
use condor_geometry::{
    Point2, Polygon, PolygonScene, PolygonSearchRequest, WorldBounds,
    continuous::{PolygonPathfinder, PolygonSearchError},
    shortest_path_map::{
        ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuilder,
    },
    topological_fracture_search::TopologicalFractureSearch,
    visibility_graph::VisibilityGraph,
};

fn rectangle(x: f64, y: f64, width: f64, height: f64) -> Polygon {
    let p = Point2::new;
    Polygon::new(vec![
        p(x, y),
        p(x + width, y),
        p(x + width, y + height),
        p(x, y + height),
    ])
}

enum Route {
    Direct,
    Detour,
    NoPath,
}

fn check_directions(scene: &PolygonScene, origin: Point2, end: Point2, expected: Route) {
    let clear = matches!(expected, Route::Direct);
    for (start, goal) in [(origin, end), (end, origin)] {
        let request = PolygonSearchRequest::new(start, goal);
        scene.validate(request).unwrap();
        assert_eq!(scene.segment_is_walkable(start, goal), clear);
        let map = ContinuousShortestPathMap.preprocess(scene, start).unwrap();
        for (name, result) in [
            ("online", VisibilityGraph.search(scene, request)),
            ("prepared", map.query(goal)),
            ("fracture", TopologicalFractureSearch.search(scene, request)),
        ] {
            let result = result.unwrap();
            if matches!(expected, Route::NoPath) {
                assert!(
                    matches!(result, SearchOutcome::NoPath { .. }),
                    "{name}: {result:?}"
                );
                continue;
            }
            let path = result.path().expect("a route exists");
            assert_eq!((path.start(), path.goal()), (start, goal));
            assert_eq!(path.points().len() == 2, clear, "{name}: {path:?}");
            for leg in path.points().windows(2) {
                assert!(
                    scene.segment_is_walkable(leg[0], leg[1]),
                    "{name}: {path:?}"
                );
            }
        }
    }
}

#[test]
fn a_clear_fracture_candidate_can_still_lose_at_an_aligned_corner() {
    let p = Point2::new;
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(p(-20., -10.), p(20., 10.)),
        obstacles: vec![
            rectangle(-5., -1., 3., 5.),
            rectangle(0., -4., 2., 3.),
            rectangle(4., -1., 4., 5.),
        ],
    };
    // Turning at (-2,-1) reaches the last corner legally but loses to (0,-1).
    for y in [2., 3.] {
        let request = PolygonSearchRequest::new(p(-17., -3.), p(17., y));
        let expected = 17_f64.hypot(2.) + 8. + 9_f64.hypot(y + 1.);
        let result = TopologicalFractureSearch.search(&scene, request).unwrap();
        let path = result.path().unwrap();
        assert!((path.cost() - expected).abs() < 1e-9, "{path:?}");
        assert!(
            path.points()
                .windows(2)
                .all(|leg| scene.segment_is_walkable(leg[0], leg[1]))
        );
        let visits = result.stats().visited_nodes;
        let capped = |n| {
            TopologicalFractureSearch
                .inspect(&scene, request.with_budget(SearchBudget::max_expansions(n)))
        };
        let last = capped(visits);
        assert_eq!(last.diagnostics.visited_nodes, visits);
        assert_eq!(last.result.unwrap(), result);
        let limit = visits - 1;
        let short = capped(limit);
        assert_eq!(short.diagnostics.visited_nodes, limit);
        assert_eq!(
            short.result,
            Err(PolygonSearchError::BudgetExhausted(
                BudgetExhausted::Expansions {
                    limit,
                    expansions: limit
                }
            ))
        );
    }
}

#[test]
fn a_contact_from_another_ring_cannot_hide_a_crossing() {
    let p = Point2::new;
    for (left, right) in [(30., 110.), (99.9, 200.)] {
        let mut scene = PolygonScene {
            world_bounds: WorldBounds::new(p(-5., -10.), p(105., 10.)),
            obstacles: vec![
                Polygon::new(vec![p(3., 0.), p(2., -2.), p(2.5, -2.)]),
                rectangle(3. + left * 1e-9, -1., (right - left) * 1e-9, 2.),
            ],
        };
        check_directions(&scene, p(0., 0.), p(100., 0.), Route::Detour);
        for x in [15., 40., 70.] {
            scene.obstacles.push(rectangle(x, 4., 1., 1.));
            check_directions(&scene, p(0., 0.), p(100., 0.), Route::Detour);
        }
    }
}

#[test]
fn a_detour_must_check_the_last_leg_toward_the_goal() {
    let p = Point2::new;
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(p(-5., -10.), p(105., 10.)),
        obstacles: vec![
            Polygon::new(vec![p(3., 0.), p(2., -2.), p(2.5, -2.)]),
            rectangle(3. + 99.9e-9, -1., 100.1e-9, 2.),
            rectangle(99., -1., 1., 1.),
        ],
    };
    // The shortcut through the strip is illegal even as a leg of a detour.
    assert!(!scene.segment_is_walkable(p(0., 0.), p(100., 0.)));
    assert!(!scene.segment_is_walkable(p(100., 0.), p(0., 0.)));
    check_directions(&scene, p(0., 0.), p(101., -0.25), Route::Detour);
}

#[test]
fn a_sealed_contact_blocks_even_when_merged_with_an_endpoint() {
    let p = Point2::new;
    let end = p(131_072., 0.);
    let mut scene = PolygonScene {
        world_bounds: WorldBounds::new(p(-1., 0.), p(131_073., 10.)),
        obstacles: vec![rectangle(end.x - 1. / 8192., 0., 1. / 16384., 1.)],
    };
    check_directions(&scene, p(0., 0.), end, Route::Detour);
    scene
        .obstacles
        .extend([1., 4., 7., 10.].map(|x| rectangle(x, 4., 1., 1.)));
    check_directions(&scene, p(0., 0.), end, Route::Detour);
    scene.world_bounds.min.y = -1.;
    check_directions(&scene, p(0., 0.), end, Route::Direct);
}

#[test]
fn an_off_ray_vertex_cannot_hide_a_short_crossing() {
    let p = Point2::new;
    let d = 1. / 131_072.;
    for (x, upper) in [(-d, 3. * d / 8.), (-55. * d / 64., d / 4.)] {
        let mut scene = PolygonScene {
            world_bounds: WorldBounds::new(p(-2., -2.), p(2., 2.)),
            obstacles: vec![
                Polygon::new(vec![
                    p(x, 6. * d),
                    p(x + 14. / 64., 6. * d - 1.),
                    p(x + 15. / 64., 6. * d - 1.),
                ]),
                Polygon::new(vec![p(upper, 10. * d), p(-0.3, 1.), p(0.3, 1.)]),
            ],
        };
        check_directions(&scene, p(0., 0.), p(d, 0.), Route::Detour);
        scene.obstacles.extend(
            [(-1.75, -1.75), (-1.75, 1.5), (1.5, 1.5)].map(|(a, b)| rectangle(a, b, 0.25, 0.25)),
        );
        check_directions(&scene, p(0., 0.), p(d, 0.), Route::Detour);
        scene.world_bounds.max.x = 1e6;
        check_directions(&scene, p(0., 0.), p(d, 0.), Route::Detour);
    }
}

#[test]
fn a_full_height_wall_still_separates_a_farther_goal() {
    let p = Point2::new;
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(p(-1., -1.), p(3., 1.)),
        obstacles: vec![rectangle(0., -1., 2_f64.powi(-28), 2.)],
    };
    // Only the farther goal merges the two wall contacts.
    for x in [1., 3.] {
        check_directions(&scene, p(-1., 0.), p(x, 0.), Route::NoPath);
    }
}

#[test]
fn the_halo_of_a_short_seal_does_not_extend_the_wall() {
    let p = Point2::new;
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(p(-1., 0.), p(3., 1.)),
        obstacles: vec![Polygon::new(vec![
            p(0., 0.),
            p(2_f64.powi(-28), 0.),
            p(0.5, 0.125),
            p(-0.5, 0.125),
        ])],
    };
    check_directions(&scene, p(-1., 0.25), p(3., 0.25), Route::Direct);
}

#[test]
fn touching_free_bands_allow_travel_but_a_one_ulp_gap_blocks_it() {
    let p = Point2::new;
    // Both cuts round to the same travel parameter even when a gap exists.
    for (width, expected) in [(2e-9, Route::Direct), (2e-9_f64.next_up(), Route::Detour)] {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(p(-2., -1.), p(2., 2.)),
            obstacles: vec![rectangle(0., 0., width, 1.)],
        };
        check_directions(&scene, p(-1., 0.5), p(1., 0.5), expected);
    }
}

#[test]
fn indexed_visibility_keeps_free_edges_and_blocks_sealed_contacts() {
    let p = Point2::new;
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(p(0., 0.), p(16., 6.)),
        obstacles: [11., 1., 9., 5., 14., 3., 7.]
            .map(|x| Polygon::new(vec![p(x, 0.), p(x + 1., 0.), p(x + 1., 2.), p(x, 2.)]))
            .to_vec(),
    };
    for y in [0., 2.] {
        let request = PolygonSearchRequest::new(p(0., y), p(16., y));
        let map = ContinuousShortestPathMap
            .preprocess(&scene, request.start)
            .unwrap();
        let online = VisibilityGraph.search(&scene, request).unwrap();
        let prepared = map.query(request.goal).unwrap();
        let expected = 14.0 + 2.0 * (2.0_f64 - y).hypot(1.0);
        for result in [online, prepared] {
            let path = result.path().unwrap();
            assert!((path.cost() - expected).abs() < 1e-9);
            assert!(
                path.points()
                    .windows(2)
                    .all(|pair| scene.segment_is_walkable(pair[0], pair[1]))
            );
        }
    }
}

#[test]
fn a_ray_grazing_a_tiny_obstacle_needs_no_extra_corner() {
    let p = Point2::new;
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(p(0., 0.), p(4., 4.)),
        obstacles: vec![Polygon::new(vec![
            p(1., 1.),
            p(1.01, 1.),
            p(1.01, 1.01),
            p(1., 1.01),
        ])],
    };
    // The part of the ray inside the rectangle lies in the bottom edge's tolerance band.
    let request = PolygonSearchRequest::new(p(1., 1.), p(2.01, 1.000005));
    assert!(scene.segment_is_walkable(request.start, request.goal));

    let map = ContinuousShortestPathMap
        .preprocess(&scene, request.start)
        .unwrap();
    let online = VisibilityGraph.search(&scene, request).unwrap();
    let prepared = map.query(request.goal).unwrap();
    for result in [online, prepared] {
        assert_eq!(
            result.path().unwrap().points(),
            [request.start, request.goal]
        );
    }
}

#[test]
fn visibility_graph_exposes_the_shared_found_outcome_without_the_facade() {
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0)),
        obstacles: Vec::new(),
    };
    let request = PolygonSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 2.5));

    let outcome = VisibilityGraph
        .search(&scene, request)
        .expect("direct geometry request is valid");

    assert!(matches!(outcome, SearchOutcome::Found { .. }));
    assert_eq!(
        outcome.path().expect("fixture-free path").start(),
        request.start
    );
    assert_eq!(
        outcome.path().expect("fixture-free path").goal(),
        request.goal
    );
}
