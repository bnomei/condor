use std::collections::BTreeSet;

use super::*;
use crate::{AStar, Pathfinder, SearchBudget, SearchResult, algorithms::astar_memory::AStarMemory};

// Both live searches owe identical visits and budget decisions. Compare the
// atlas only with the path (including price) of an unlimited search.
fn live(grid: &Grid, trip: SearchRequest) -> SearchResult {
    let result = AStar.search(grid, trip);
    assert_eq!(AStarMemory.search(grid, trip), result);
    result
}

fn edit(grid: &mut Grid, doors: &[Point], prices: &[Option<NonZeroUsize>]) {
    for (&p, &price) in doors.iter().zip(prices) {
        if let Some(w) = price {
            grid.set_cell(p, Cell::Open).unwrap();
            grid.set_traversal_cost(p, w.get()).unwrap();
        } else {
            grid.set_cell(p, Cell::Blocked).unwrap();
        }
    }
}

fn diamonds(k: usize, tail: usize) -> (Grid, SearchRequest, Vec<Point>) {
    let width = 4 * k + tail + 1;
    let mut grid = Grid::new(width, 3).unwrap();
    let mut doors = Vec::new();
    for x in 0..width {
        if x >= 4 * k || x % 4 == 3 {
            for y in [0, 2] {
                grid.set_cell(Point::new(x, y), Cell::Blocked).unwrap();
            }
        } else if x % 4 == 1 {
            let upper = Point::new(x, 0);
            doors.push(upper);
            grid.set_cell(upper, Cell::Blocked).unwrap();
            grid.set_cell(Point::new(x, 1), Cell::Blocked).unwrap();
        }
    }
    (
        grid,
        SearchRequest::new(Point::new(0, 1), Point::new(width - 1, 1)),
        doors,
    )
}

#[test]
fn eight_drawbridges() {
    // A courier can cross each canal via a drawbridge or its permanent ferry.
    let (mut grid, trip, doors) = diamonds(8, 0);
    let atlas = DoorAtlas::new(&grid, trip.start, trip.goal, &doors).unwrap();
    let mut routes = BTreeSet::new();
    for mask in 0u16..256 {
        let prices =
            std::array::from_fn::<_, 8, _>(|i| NonZeroUsize::new(usize::from(mask >> i & 1)));
        edit(&mut grid, &doors, &prices);
        let answer = atlas.query(&prices).unwrap().unwrap();
        assert_eq!(live(&grid, trip).unwrap().path(), Some(&answer));
        assert_eq!(answer.cost(), 48);
        for (i, door) in doors.iter().enumerate() {
            assert_eq!(answer.steps().contains(door), mask >> i & 1 == 1);
        }
        let ids: Vec<_> = answer
            .steps()
            .iter()
            .map(|&p| grid.index_of(p).unwrap())
            .collect();
        if mask == 0x53 {
            println!(
                "bridges open={mask:08b} cost={} courier={ids:?}",
                answer.cost()
            );
        }
        assert!(routes.insert(ids));
    }
    println!(
        "drawbridges: {} distinct cost-48 routes, one atlas",
        routes.len()
    );
    for tolls in [[1, 3, 0, 7, 1, 4, 2, 1], [4, 1, 1, 0, 1, 2, 1, 0]] {
        let prices = tolls.map(NonZeroUsize::new);
        edit(&mut grid, &doors, &prices);
        let answer = atlas.query(&prices).unwrap().unwrap();
        assert_eq!(live(&grid, trip).unwrap().path(), Some(&answer));
        let crossed: Vec<_> = doors
            .iter()
            .enumerate()
            .filter_map(|(i, p)| answer.steps().contains(p).then_some(i))
            .collect();
        println!(
            "tolls={tolls:?} bridges taken={crossed:?} cost={}",
            answer.cost()
        );
    }
}

#[test]
fn leg_and_merge_ties() {
    for (rows, s, t, doors, expected) in [
        (
            "#11/#11/1#1/111",
            1,
            6,
            vec![8],
            vec![1, 4, 5, 8, 11, 10, 9, 6],
        ),
        ("11/11", 0, 3, vec![2, 1], vec![0, 1, 3]),
        ("71#/111/##1", 0, 8, vec![1, 4], vec![0, 1, 4, 5, 8]),
        ("753/351/##1", 0, 8, vec![1, 4], vec![0, 1, 2, 5, 8]),
        ("721/121/##1", 0, 8, vec![1, 4], vec![0, 3, 4, 5, 8]),
        ("721/123/##1", 0, 8, vec![1, 4], vec![0, 3, 4, 5, 8]),
    ] {
        let grid = Grid::try_from_rows(rows.split('/')).unwrap();
        let p = |i| grid.point_from_index(i);
        let doors: Vec<_> = doors.into_iter().map(p).collect();
        let prices: Vec<_> = doors
            .iter()
            .map(|&d| NonZeroUsize::new(grid.traversal_cost(d).unwrap()))
            .collect();
        let route = DoorAtlas::new(&grid, p(s), p(t), &doors)
            .unwrap()
            .query(&prices)
            .unwrap()
            .unwrap();
        let actual = live(&grid, SearchRequest::new(p(s), p(t))).unwrap();
        assert_eq!(actual.path(), Some(&route), "{rows}");
        assert_eq!(
            route.steps(),
            expected.iter().copied().map(p).collect::<Vec<_>>()
        );
        if t == 6 {
            let wrong = AStar
                .search(&grid, SearchRequest::new(p(s), doors[0]))
                .unwrap();
            assert_eq!(wrong.path().unwrap().steps()[1], p(2));
            println!("leg-goal A* starts 1,2; true goal starts 1,4");
        }
        println!("{rows} {expected:?} cost={}", route.cost());
    }
}

#[test]
fn absence_maximum_and_validation() {
    let mut grid = Grid::try_from_rows(["1##21"]).unwrap();
    let [s, a, b, t] = [0, 1, 2, 4].map(|i| grid.point_from_index(i));
    let atlas = DoorAtlas::new(&grid, s, t, &[b, a]).unwrap();
    assert_eq!(atlas.query(&[None]), Err(AtlasError::WrongDoorCount));
    for door in [s, t, a, Point::new(5, 0)] {
        assert_eq!(
            DoorAtlas::new(&grid, s, t, &[a, door]).err(),
            Some(AtlasError::InvalidDoor(door))
        );
    }
    assert_eq!(
        DoorAtlas::new(&grid, a, b, &[]).err(),
        Some(AtlasError::Endpoint(GridSearchError::InvalidStart {
            point: a
        }))
    );
    assert_eq!(
        DoorAtlas::new(&grid, s, b, &[]).err(),
        Some(AtlasError::Endpoint(GridSearchError::InvalidGoal {
            point: b
        }))
    );
    let same = DoorAtlas::new(&grid, t, t, &[a]).unwrap();
    assert_eq!(same.query(&[None]).unwrap().unwrap().steps(), &[t]);
    for (pair, expected) in [
        ([0, 1], None),
        ([1, 0], None),
        ([2, usize::MAX - 5], Some(usize::MAX)),
        ([2, usize::MAX - 4], None),
        ([1, 1], Some(5)),
    ] {
        let prices = pair.map(NonZeroUsize::new);
        edit(&mut grid, &[b, a], &prices);
        let got = atlas.query(&prices).unwrap();
        assert_eq!(got.as_ref().map(Path::cost), expected);
        assert_eq!(
            live(&grid, SearchRequest::new(s, t)).unwrap().path(),
            got.as_ref()
        );
        // Force the same wide price into a fixed leg, including setup overflow.
        assert_eq!(
            DoorAtlas::new(&grid, s, t, &[])
                .unwrap()
                .query(&[])
                .unwrap(),
            got
        );
        println!("adjacent doors={pair:?} total={expected:?}");
    }
}

#[test]
fn long_cheap_approaches_to_a_costly_join() {
    // Two arms of a square meet at a four-coin gantry, one step before home.
    let mut grid = Grid::new(34, 33).unwrap();
    for y in 0..32 {
        grid.set_cell(Point::new(33, y), Cell::Blocked).unwrap();
        if y > 0 {
            for x in 1..32 {
                grid.set_cell(Point::new(x, y), Cell::Blocked).unwrap();
            }
        }
    }
    grid.set_traversal_cost(Point::new(32, 32), 4).unwrap();
    let trip = SearchRequest::new(Point::new(0, 0), Point::new(33, 32));
    let doors = [Point::new(1, 0), Point::new(0, 3)];
    let atlas = DoorAtlas::new(&grid, trip.start, trip.goal, &doors).unwrap();
    // When both doors reset the run, the later door on the left starts
    // nearer the true goal. Its predecessor at the gantry has the larger ID.
    for (price, expected) in [
        (1, Some(0)),
        (2, Some(1)),
        (usize::MAX - 67, Some(1)),
        (usize::MAX - 66, None),
        (0, None),
    ] {
        let prices = [NonZeroUsize::new(price); 2];
        edit(&mut grid, &doors, &prices);
        let result = atlas.query(&prices).unwrap();
        assert_eq!(live(&grid, trip).unwrap().path(), result.as_ref());
        assert_eq!(
            result
                .as_ref()
                .map(|path| doors.iter().position(|p| path.steps().contains(p)).unwrap()),
            expected
        );
        assert_eq!(
            result.as_ref().map(Path::cost),
            expected.map(|_| price + 67)
        );
        println!(
            "gantry charge={price}, arm={expected:?}, total={:?}",
            result.as_ref().map(Path::cost)
        );
    }
}

#[test]
fn output_includes_the_entire_approach() {
    for tail in [0, 64, 4096] {
        let (mut grid, trip, doors) = diamonds(3, tail);
        let atlas = DoorAtlas::new(&grid, trip.start, trip.goal, &doors).unwrap();
        let prices = [1, 0, 1].map(NonZeroUsize::new);
        edit(&mut grid, &doors, &prices);
        let route = atlas.query(&prices).unwrap().unwrap();
        assert_eq!(route.len(), 19 + tail);
        assert_eq!(live(&grid, trip).unwrap().path(), Some(&route));
        println!("tail={tail} points={} cost={}", route.len(), route.cost());
    }
}

#[test]
fn same_route_different_budgets() {
    let mut grid = Grid::try_from_rows(["11#", "113"]).unwrap();
    let [s, a, b, t] = [0, 1, 3, 5].map(|i| grid.point_from_index(i));
    let trip = SearchRequest::new(s, t);
    let atlas = DoorAtlas::new(&grid, s, t, &[a, b]).unwrap();
    let mut prior = None;
    for (tolls, visits) in [([1, 0], 4), ([1, 1], 5)] {
        let prices = tolls.map(NonZeroUsize::new);
        edit(&mut grid, &[a, b], &prices);
        let route = atlas.query(&prices).unwrap().unwrap();
        assert_eq!(prior.get_or_insert_with(|| route.clone()), &route);
        let fresh = live(&grid, trip).unwrap();
        assert_eq!(fresh.path(), Some(&route));
        assert_eq!(fresh.visited_nodes(), visits);
        let capped = live(&grid, trip.with_budget(SearchBudget::max_expansions(4)));
        if visits == 4 {
            assert_eq!(capped.as_ref().unwrap().path(), Some(&route));
        } else {
            assert!(matches!(capped, Err(GridSearchError::BudgetExhausted(_))));
        }
        println!(
            "{tolls:?} same cost-{} route, live visits={visits}, cap4={capped:?}",
            route.cost()
        );
    }
}
