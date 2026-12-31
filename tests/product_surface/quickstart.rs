//! Quickstart workflows through `condor`, including direct use of re-exported
//! plans, paths and errors without conversion to or from the owning crate's types.

use std::error::Error;

use condor::{
    AStar, Cell, ContinuousShortestPathMap, Grid, Navmesh, NavmeshCell, NavmeshPathfinder,
    NavmeshPortal, NavmeshQuery, Pathfinder, Point, Point2, Polyanya, Polygon, PolygonPathfinder,
    PolygonScene, PolygonSearchRequest, PolygonShortestPathMap, PolygonShortestPathMapBuilder,
    PreparedNavmeshBuilder, SearchRequest, SolverPortfolio, SolverUseCase, TRAStarBuilder,
    VisibilityGraph,
};

#[test]
fn quickstart_suite_smoke() -> Result<(), Box<dyn Error>> {
    let recommendation = SolverPortfolio::recommend(SolverUseCase::StaticUnweightedGrid);
    assert_eq!(recommendation.solver_surface().public_entrypoint(), "AStar");

    let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
    grid.set_cell(Point::new(2, 2), Cell::Blocked)?;
    let grid_result = AStar.search(
        &grid,
        SearchRequest::new(Point::new(0, 0), Point::new(4, 4)),
    )?;
    assert!(grid_result.is_found());

    let scene = build_polygon_scene();
    scene.validate(PolygonSearchRequest::new(
        Point2::new(0.5, 0.5),
        Point2::new(4.5, 4.5),
    ))?;
    let poly_result = VisibilityGraph.search(
        &scene,
        PolygonSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(4.5, 4.5)),
    )?;
    assert!(poly_result.is_found());

    let map = ContinuousShortestPathMap.preprocess(&scene, Point2::new(0.5, 0.5))?;
    let map_result = map.query(Point2::new(4.5, 2.5))?;
    assert!(map_result.is_found());

    let (navmesh, query) = quickstart_navmesh();
    navmesh.validate()?;
    assert!(Polyanya.search(&navmesh, query)?.is_found());

    let prepared = TRAStarBuilder.preprocess(&navmesh)?;
    assert!(prepared.search(query)?.is_found());

    Ok(())
}

#[test]
fn terrain_view_preserves_grid_owner_types() -> Result<(), Box<dyn Error>> {
    use condor::TerrainSkeleton;

    let grid = condor::grid![".........", "999999999", "........."]?;
    let terrain: condor_grid::TerrainSkeleton<'_> = TerrainSkeleton::new(&grid);
    let start = Point::new(0, 0);
    for goal in [Point::new(8, 2), Point::new(8, 0)] {
        let walk: Result<Option<condor::Path>, condor::GridSearchError> =
            terrain.query(start, goal);
        let fresh = AStar.search(&grid, SearchRequest::new(start, goal))?;
        assert_eq!(walk?.as_ref(), fresh.path());
    }
    Ok(())
}

#[test]
fn cheapest_walk_queries_preserve_grid_owner_types() -> Result<(), Box<dyn Error>> {
    use condor::{
        AllOptimalPaths, AllOptimalPathsResult, OptimalPathCount, OptimalPathCountResult,
        ShortestPathCount,
    };

    let grid = condor::grid!["..", ".."]?;
    let trip = SearchRequest::new(Point::new(0, 0), Point::new(1, 1));
    let counter: condor_grid::ShortestPathCount = ShortestPathCount;
    let count: OptimalPathCountResult = counter.count(&grid, trip);
    let summary: condor_grid::OptimalPathCount = *count?.path().unwrap();
    assert_eq!(summary, OptimalPathCount { cost: 2, paths: 2 });
    let preview: condor_grid::AllOptimalPaths = AllOptimalPaths { max_paths: 1 };
    let walks: AllOptimalPathsResult = preview.enumerate(&grid, trip);
    assert_eq!(walks?.path().unwrap().len(), 1);
    Ok(())
}

#[test]
fn exact_fares_preserve_grid_owner_types() -> Result<(), Box<dyn Error>> {
    use condor::{FareCount, FareError, FareLimits, FareMenu};

    let grid = condor::grid!["..."]?;
    let (start, goal) = (Point::new(0, 0), Point::new(2, 0));
    let limits: condor_grid::FareLimits = FareLimits {
        scratch_bytes: 4096,
        work: 16,
    };
    let result: Result<Option<condor_grid::FareMenu>, condor_grid::FareError> =
        FareMenu::count(&grid, start, goal, 0, limits);
    let menu = result?.unwrap();
    let counts: [condor_grid::FareCount; 9] = menu.routes;
    assert_eq!(counts[0], FareCount::AboveCap);
    assert_eq!(counts[1..], [FareCount::Exact(0); 8]);
    let error: FareError =
        FareMenu::count(&grid, start, goal, 0, FareLimits { work: 0, ..limits }).unwrap_err();
    assert_eq!(error, FareError::Work);
    Ok(())
}

#[test]
fn route_clearance_preserves_grid_owner_types() -> Result<(), Box<dyn Error>> {
    use condor::{Booking, BookingBlock, Clearance, RouteEdit, RouteEditError, RouteEditLimits};

    let grid = condor::grid!["..", ".."]?;
    let (start, goal) = (Point::new(0, 0), Point::new(1, 1));
    let before = [start, Point::new(0, 1), goal];
    let after = [start, Point::new(1, 0), goal];
    let limits: condor_grid::RouteEditLimits = RouteEditLimits {
        ranks: 3,
        edits: 1,
        bookings: 1,
    };
    let pair: condor_grid::RouteEdit<'_> = RouteEdit::prepare(&grid, &before, &after, limits)?;
    let block: condor_grid::BookingBlock = BookingBlock::Step(start, after[1]);
    let booking: condor_grid::Booking = Booking {
        ticket: 9,
        tick: 0,
        block,
    };
    let result: Result<condor_grid::Clearance, condor_grid::RouteEditError> =
        pair.clearance(&[booking]);
    let plan: Clearance = result?;
    assert_eq!(plan.replacement, [9]);
    assert_eq!(pair.script()?, [1]);
    assert_eq!(pair.clearance(&[booking; 2]), Err(RouteEditError::Limit));
    Ok(())
}

#[test]
fn route_menus_preserve_grid_owner_types() -> Result<(), Box<dyn Error>> {
    use condor::{
        DetourCount, DetourError, DetourRank, GridSearchError, RouteClassCount, RouteClassError,
        RouteClasses, TwoStepDetours,
    };

    let mut grid = Grid::new(3, 2)?;
    let (start, goal) = (Point::new(0, 0), Point::new(2, 0));
    let choices: condor_grid::RouteClasses<'_> = RouteClasses::build(&grid, goal)?;
    let point = Point::new(3, 0);
    let error: condor_grid::RouteClassError = choices.select(point, 0).unwrap_err();
    assert_eq!(
        error,
        RouteClassError::Endpoint(GridSearchError::InvalidStart { point })
    );
    let count: condor_grid::RouteClassCount = choices.count(start)?.unwrap();
    assert_eq!(
        count,
        RouteClassCount {
            cost: 2,
            classes: 1
        }
    );
    let late: condor_grid::TwoStepDetours<'_> =
        TwoStepDetours::build(&grid, start, goal, Some(1))?.unwrap();
    let count: condor_grid::DetourCount = late.count();
    assert_eq!(
        count,
        DetourCount {
            value: 1,
            clipped: true
        }
    );
    let rank: condor_grid::DetourRank = late.rank(late.select(0)?.unwrap().steps());
    assert_eq!(rank, DetourRank::At(0));
    grid.set_traversal_cost(goal, 2)?;
    let error: condor_grid::DetourError = TwoStepDetours::build(&grid, start, goal, None)
        .err()
        .unwrap();
    assert_eq!(error, DetourError::Weighted);
    Ok(())
}

#[test]
fn patrols_and_door_cuts_share_the_grid_but_have_different_price_ranges()
-> Result<(), Box<dyn Error>> {
    use condor::{DoorCuts, DoorCutsError, KShortestPathsResult, YenKShortest};

    let mut grid = condor::grid!["..."]?;
    let [start, gate, goal] = [0, 1, 2].map(|x| Point::new(x, 0));
    grid.set_traversal_cost(gate, usize::MAX)?;
    let patrol: condor_grid::YenKShortest = YenKShortest { k: 2 };
    let ranked: KShortestPathsResult = patrol.k_shortest(&grid, SearchRequest::new(start, goal));
    assert!(!ranked?.is_found());

    let cuts: condor_grid::DoorCuts = DoorCuts::find(&grid, start, goal, &[gate], 0)?.unwrap();
    assert_eq!(cuts.price, usize::MAX as u128 + 1);
    assert_eq!(cuts.singles, [0]);
    let duplicate: condor_grid::DoorCutsError = DoorCutsError::DuplicateDoor(1);
    assert_eq!(
        DoorCuts::find(&grid, start, goal, &[gate, gate], 0),
        Err(duplicate)
    );
    grid.set_cell(gate, Cell::Blocked)?;
    assert_eq!(DoorCuts::find(&grid, start, goal, &[], 0)?, None);
    Ok(())
}

#[test]
fn turn_budget_exposes_the_grid_menu_and_owned_path() -> Result<(), Box<dyn Error>> {
    use condor::{Path, TurnBudget, TurnBudgetError};

    let grid = condor::grid!["1161", "2112"]?;
    let (start, goal) = (Point::new(0, 0), Point::new(3, 0));
    let error: condor_grid::TurnBudgetError = TurnBudget::build(&grid, start, goal, 0).unwrap_err();
    assert_eq!(error, TurnBudgetError::LabelLimit);
    let menu: condor_grid::TurnBudget<'_> = TurnBudget::build(&grid, start, goal, 64)?;
    assert!(menu.breakpoints().eq([(6, 3), (7, 2), (8, 0)]));
    let path: Path = menu.route(7)?.unwrap();
    assert_eq!(path.cost(), 7);
    Ok(())
}

#[test]
fn backup_routes_expose_both_cards_and_wide_fares() -> Result<(), Box<dyn Error>> {
    use condor::{BackupRoutes, BackupRoutesError};

    let grid = condor::grid!["715", "412"]?;
    let (start, goal) = (Point::new(0, 0), Point::new(2, 1));
    let gates = [Point::new(1, 0), Point::new(1, 1)];
    let error: condor_grid::BackupRoutesError =
        BackupRoutes::find(&grid, start, goal, &[goal]).unwrap_err();
    assert_eq!(error, BackupRoutesError::EndpointDoor(0));
    let plan: condor_grid::BackupRoutes = BackupRoutes::find(&grid, start, goal, &gates)?.unwrap();
    let BackupRoutes {
        routes,
        fares,
        total,
    } = plan;
    assert_eq!(total, 15_u128);
    assert_eq!(fares.iter().sum::<u128>(), total);
    assert!(routes.iter().all(|route| grid.path_is_walkable(route)));
    let capped =
        |nodes: usize| BackupRoutes::find_capped(&grid, start, goal, &gates, 8_u128, nodes);
    let refused: condor_grid::BackupRoutesError = capped(0).unwrap_err();
    assert_eq!(refused, BackupRoutesError::NodeLimit);
    let affordable: condor_grid::BackupRoutes = capped(4)?.unwrap();
    assert_eq!(affordable.total, total);
    Ok(())
}

#[test]
fn shared_goal_exports_keep_owner_identity_and_allow_different_ties() -> Result<(), Box<dyn Error>>
{
    use std::collections::BTreeMap;

    use condor::{CanonicalAStarField, LoadSplit, LoadSplitError, LoadSplitPlan};

    let grid = condor::grid!["...", "...", "..."]?;
    let p = Point::new;
    let depot = p(2, 2);
    let [east, south] = [p(2, 1), p(1, 2)];
    let flexible = p(1, 1);
    let field: condor_grid::CanonicalAStarField = CanonicalAStarField::new(&grid, depot)?;
    assert_eq!(
        field.query(flexible)?.unwrap().steps(),
        &[flexible, east, depot]
    );

    let planner: condor_grid::LoadSplit<'_> = LoadSplit::new(&grid, depot, &[east, south])?;
    let mut orders = BTreeMap::from([(9, p(2, 3)), (1, flexible)]);
    let error: condor_grid::LoadSplitError = planner.dispatch(&orders).unwrap_err();
    assert_eq!(error, LoadSplitError::InvalidStart(9));
    orders.insert(9, p(2, 0)); // Only the second order needs the eastern approach.
    let plan: condor_grid::LoadSplitPlan = planner.dispatch(&orders)?;
    let LoadSplitPlan { routes, peak, .. } = plan;
    assert_eq!(peak, 1);
    assert_eq!(routes[0].1.steps(), &[flexible, south, depot]);
    Ok(())
}

#[test]
fn waypoint_shortcuts_share_the_any_angle_owner_types() -> Result<(), Box<dyn Error>> {
    use condor::{AnyAnglePath, ShortcutError, WaypointShortcut, any_angle, shortcut_waypoints};

    let grid = Grid::new(3, 4)?;
    let stops = [
        Point2::new(0.0, 0.0),
        Point2::new(3.0, 0.0),
        Point2::new(3.0, 4.0),
    ];
    let route: Result<WaypointShortcut, ShortcutError> = shortcut_waypoints(&grid, &stops);
    let route: any_angle::WaypointShortcut = route?;
    let owner: condor_grid::WaypointShortcut = route;
    let path: &AnyAnglePath = owner.path();
    assert_eq!(owner.kept_indices(), [0, 2]);
    assert_eq!(path.points(), [stops[0], stops[2]]);
    let error: any_angle::ShortcutError = any_angle::shortcut_waypoints(&grid, &[]).unwrap_err();
    let error: condor_grid::ShortcutError = error;
    assert_eq!(error, ShortcutError::Empty);
    Ok(())
}

#[test]
fn departure_windows_preserve_owner_types_and_play_from_spawn() -> Result<(), Box<dyn Error>> {
    use condor::{DepartureError, DepartureRange, DepartureWindows, MapfAgentPath, mapf};

    let grid = condor::grid!["..."]?;
    let [goal, start, end] = [0, 1, 2].map(|x| Point::new(x, 0));
    let van = MapfAgentPath::new("van", vec![goal, start, end]);
    let book: mapf::DepartureWindows = DepartureWindows::prepare(&grid, &[van], start, goal, 5)?;
    let owner: condor_grid::DepartureWindows = book;
    let range: mapf::DepartureRange = owner.ranges().next().unwrap();
    let range: condor_grid::DepartureRange = range;
    let DepartureRange {
        first,
        last,
        floor,
        moves,
    } = range;
    assert_eq!((first, last), (2, 4));
    for t in first..=last {
        assert_eq!(owner.arrival(t)?, Some(floor.max(t + moves)));
    }
    let path: Vec<Point> = owner.path(first)?.unwrap();
    assert_eq!(path, [start, goal]);
    let error: mapf::DepartureError = owner.arrival(6).unwrap_err();
    let error: condor_grid::DepartureError = error;
    assert_eq!(error, DepartureError::Horizon);
    Ok(())
}

#[test]
fn reroute_preserves_named_mapf_types_at_both_paths() -> Result<(), Box<dyn Error>> {
    use condor::{
        MapfAgent, MapfAgentPath, MapfObjective, MapfPlan, MapfProblem, Reroute, RerouteError,
        mapf, reroute_after_closure,
    };

    let [a, b, c, d] = [
        Point::new(0, 0),
        Point::new(1, 0),
        Point::new(0, 1),
        Point::new(1, 1),
    ];
    let problem = MapfProblem {
        problem_id: "delivery".into(),
        grid: Grid::new(2, 2)?,
        agents: vec![MapfAgent::new("Kai", a, d)],
        objective: MapfObjective::Makespan,
    };
    let issued = MapfPlan::new(vec![MapfAgentPath::new("Kai", vec![a, b, d])]);
    let result: Result<Option<mapf::Reroute>, mapf::RerouteError> =
        reroute_after_closure(&problem, &issued, 2, b);
    let owner: condor_grid::Reroute = result?.unwrap();
    let Reroute { plan, changed_ids } = owner;
    assert_eq!(changed_ids, ["Kai"]);
    assert_eq!(plan.agent_paths[0].positions, [a, c, d]);
    let error: condor_grid::RerouteError =
        mapf::reroute_after_closure(&problem, &issued, 2, d).unwrap_err();
    assert_eq!(error, RerouteError::Invalid);
    Ok(())
}

#[test]
fn interchangeable_bays_use_the_same_mapf_types_at_both_paths() -> Result<(), Box<dyn Error>> {
    use condor::{
        BayDelayError, BayDelays, BayRescue, MapfTargetAssignment, TargetAssignment,
        TargetAssignmentError, mapf,
    };

    let grid = condor::grid!["..."]?;
    let starts = [Point::new(0, 0)];
    let bays = [Point::new(2, 0)];
    let matcher: mapf::MapfTargetAssignment = MapfTargetAssignment;
    let result: Result<mapf::TargetAssignment, mapf::TargetAssignmentError> =
        matcher.assign(&grid, &starts, &bays);
    let assignment: condor_grid::TargetAssignment = result?;
    let TargetAssignment {
        goal_of,
        total_distance,
    } = assignment;
    assert_eq!(goal_of, [0]);
    let error: condor_grid::TargetAssignmentError =
        matcher.assign(&grid, &starts, &[]).unwrap_err();
    assert!(matches!(
        error,
        TargetAssignmentError::NotEnoughGoals { .. }
    ));

    let shift: mapf::BayDelays<'_> = BayDelays::prepare(&grid, &starts, &bays, 2)?;
    let error: mapf::BayDelayError = shift.rescue(&[]).unwrap_err();
    assert_eq!(error, BayDelayError::Invalid);
    let answer: mapf::BayRescue = shift.rescue(&[1])?.unwrap();
    let owner: condor_grid::BayRescue = answer;
    let BayRescue {
        delayed,
        moves,
        plan,
    } = owner;
    assert_eq!(delayed, [0]);
    assert_eq!(moves, total_distance);
    assert_eq!(plan.agent_paths[0].positions.last(), Some(&bays[0]));
    Ok(())
}

#[test]
fn edited_walk_and_visit_exports_keep_owner_identity() -> Result<(), Box<dyn Error>> {
    use condor::{DoorVisitQuote, DoorVisits, DoorVisitsError, RepairableAStarField};
    use std::num::NonZeroUsize;

    let grid = condor::grid![".#."]?;
    let [start, gate, goal] = [0, 1, 2].map(|x| Point::new(x, 0));
    let mut field: condor_grid::RepairableAStarField = RepairableAStarField::new(&grid, goal)?;
    assert_eq!(field.query(start)?, None);
    let mut trip: condor_grid::DoorVisits = DoorVisits::new(grid, start, goal, &[gate])?;
    let error: condor_grid::DoorVisitsError = trip.edit(&[]).unwrap_err();
    assert_eq!(error, DoorVisitsError::WrongDoorCount);

    let price = NonZeroUsize::new(3);
    field.apply(&[(gate, price)])?;
    let walk = field.query(start)?.unwrap();
    assert_eq!(walk.steps(), &[start, gate, goal]);
    assert_eq!(walk.cost(), 4);
    trip.edit(&[price])?;
    let quote: DoorVisitQuote<'_> = trip.quote().unwrap();
    let quote: condor_grid::DoorVisitQuote<'_> = quote;
    assert_eq!(quote.select(2), Some(gate));
    assert_eq!(quote.result(Some(3))?.path(), Some(&walk));
    Ok(())
}

#[test]
fn fixed_trip_previews_keep_distinct_tie_and_price_contracts() -> Result<(), Box<dyn Error>> {
    use std::num::NonZeroUsize;

    use condor::{DoorAtlas, EditBand, EditBandRoute};

    let mut grid = condor::grid!["..", ".."]?;
    let [start, east, south, goal] = [0, 1, 2, 3].map(|i| grid.point_from_index(i));
    let open = NonZeroUsize::new(1);
    let max = Some(NonZeroUsize::MAX);
    let tied = AStar.search(&grid, SearchRequest::new(start, goal))?;
    let atlas: condor_grid::DoorAtlas = DoorAtlas::new(&grid, start, goal, &[south, east])?;
    grid.set_traversal_cost(goal, 3)?;
    assert_eq!(atlas.query(&[None, None])?, None);
    assert_eq!(
        atlas.query(&[open, None])?.unwrap().steps(),
        &[start, south, goal]
    );
    assert_eq!(atlas.query(&[open, open])?.as_ref(), tied.path());
    assert_eq!(atlas.query(&[max, None])?, None);
    let exact = atlas
        .query(&[NonZeroUsize::new(usize::MAX - 1), None])?
        .unwrap();
    assert_eq!(exact.cost(), usize::MAX);

    let mut band: condor_grid::EditBand<'_> = EditBand::new(&grid, start, goal)?;
    let wide: EditBandRoute = band
        .preview(&[(east, None), (south, None), (south, max)])?
        .unwrap();
    let (price, steps): condor_grid::EditBandRoute = wide;
    assert_eq!(band.preview(&[(east, None), (south, None)])?, None);
    let (base_price, base_steps) = band.preview(&[])?.unwrap();
    assert_eq!(base_price, 4);
    assert!(base_steps == [start, east, goal] || base_steps == [start, south, goal]);
    assert_eq!(price, usize::MAX as u128 + 3);
    assert_eq!(steps, [start, south, goal]);
    Ok(())
}

#[test]
fn route_pins_survive_edits_but_do_not_rebind_or_buy_detours() -> Result<(), Box<dyn Error>> {
    use condor::{Path, RoutePin, RoutePinError, RoutePins, RoutePost};

    let mut grid = condor::grid!["...", ".#.", "..."]?;
    let [start, tower, goal] = [0, 1, 2].map(|x| Point::new(x, 1));
    let post: condor_grid::RoutePost = RoutePost {
        key: 42,
        generation: 7,
        cell: tower,
    };
    let live = |key| (key == post.key).then_some(post);
    let [north, south] = [0, 2].map(|y| {
        let [a, b, c] = [0, 1, 2].map(|x| Point::new(x, y));
        Path::from_steps(vec![start, a, b, c, goal]).unwrap()
    });
    let pins: [condor_grid::RoutePin; 2] =
        [&north, &south].map(|path| RoutePin::pick(&grid, post, path).unwrap());
    let trip: condor_grid::RoutePins<'_> = RoutePins::new(&grid, start, goal)?;
    assert_eq!(trip.query(&pins[..1], live)?, north);
    assert_eq!(trip.query(&pins[1..], live)?, south);
    let conflict: condor_grid::RoutePinError = trip.query(&pins, live).unwrap_err();
    assert!(matches!(
        conflict,
        RoutePinError::Conflict {
            price: 4,
            from: 1,
            to: 0
        }
    ));
    let reverse = RoutePins::new(&grid, goal, start)?;
    assert_eq!(
        reverse.query(&pins, |_| None),
        Err(RoutePinError::DifferentTrip(0))
    );

    grid.set_traversal_cost(Point::new(1, 2), 2)?;
    assert!(RoutePin::pick(&grid, post, &south).is_none()); // Stale displayed price.
    let rebuilt = RoutePins::new(&grid, start, goal)?;
    assert_eq!(
        rebuilt.query(&pins, live),
        Err(RoutePinError::NotAtBest { price: 4, pin: 1 })
    );
    assert_eq!(rebuilt.query(&[], live)?, north);
    let replacement = RoutePost {
        generation: 8,
        ..post
    };
    assert_eq!(
        rebuilt.query(&pins, |_| Some(replacement)),
        Err(RoutePinError::Lost(0))
    );
    Ok(())
}

#[test]
fn toll_windows_keep_steps_and_report_a_changed_start() -> Result<(), Box<dyn Error>> {
    use std::num::NonZeroUsize;

    use condor::TollWindows;

    let mut grid = condor::grid!["141", "612"]?;
    let [west, ramp, east, depot] = [0, 1, 2, 4].map(|i| grid.point_from_index(i));
    let windows: condor_grid::TollWindows<'_> = TollWindows::new(&grid, depot)?;
    let slider: condor_grid::TollSlider<'_> = windows.slider(ramp).unwrap();
    assert_eq!(slider.prices(), 3..=6);
    let fee = |n| NonZeroUsize::new(n).unwrap();
    assert_eq!(slider.preview(fee(2)).err(), Some(east));
    let witness = slider.preview(fee(7)).err().unwrap();
    assert_eq!(witness, west);
    for price in [3, 6] {
        let view: condor_grid::TollPreview<'_> = slider.preview(fee(price)).unwrap();
        let order = view.query(west)?.unwrap();
        assert_eq!(order.steps(), &[west, ramp, depot]);
        assert_eq!(order.cost(), price + 1);
        assert_eq!(view.price(west)?, Some(order.cost()));
        assert_eq!(view.price(ramp)?, Some(1));
    }
    grid.set_traversal_cost(ramp, 7)?;
    let changed = AStar.search(&grid, SearchRequest::new(witness, depot))?;
    assert!(!changed.path().unwrap().steps().contains(&ramp));
    let rebuilt = TollWindows::new(&grid, depot)?;
    assert_eq!(
        rebuilt.slider(ramp).unwrap().preview(fee(6)).err(),
        Some(west)
    );
    Ok(())
}

fn quickstart_navmesh() -> (Navmesh, NavmeshQuery) {
    let navmesh = Navmesh::new(
        vec![
            NavmeshCell::new(
                "left",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(2.0, 0.0),
                    Point2::new(2.0, 2.0),
                    Point2::new(0.0, 2.0),
                ],
            ),
            NavmeshCell::new(
                "right",
                vec![
                    Point2::new(2.0, 0.0),
                    Point2::new(4.0, 0.0),
                    Point2::new(4.0, 2.0),
                    Point2::new(2.0, 2.0),
                ],
            ),
        ],
        vec![NavmeshPortal {
            left_cell: 0,
            right_cell: 1,
            start: Point2::new(2.0, 0.0),
            end: Point2::new(2.0, 2.0),
        }],
    );
    (
        navmesh,
        NavmeshQuery::new(Point2::new(0.5, 1.0), Point2::new(3.5, 1.0)),
    )
}

fn build_polygon_scene() -> PolygonScene {
    let bounds = condor::polygonal::WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(6.0, 6.0));
    let blocker = Polygon::new(vec![
        Point2::new(2.0, 1.0),
        Point2::new(3.0, 1.0),
        Point2::new(3.0, 3.0),
        Point2::new(2.0, 3.0),
    ]);
    PolygonScene {
        world_bounds: bounds,
        obstacles: vec![blocker],
    }
}
