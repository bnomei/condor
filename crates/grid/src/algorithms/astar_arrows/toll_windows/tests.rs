use super::*;
use crate::{AStar, Pathfinder, SearchRequest};

fn fresh(grid: &Grid, start: Point, goal: Point) -> Option<Path> {
    AStar
        .search(grid, SearchRequest::new(start, goal))
        .unwrap()
        .path()
        .cloned()
}

#[test]
fn quay_dispatch_example() {
    // Two boats unload on opposite sides of the upper quay. The middle ramp
    // triggers a crane; the outer ramps go directly to the depot below it.
    let grid = Grid::try_from_rows(["141", "612"]).unwrap();
    let [west, ramp, east, depot] = [0, 1, 2, 4].map(|i| grid.point_from_index(i));
    let map = TollWindows::new(&grid, depot).unwrap();
    let slider = map.slider(ramp).unwrap();
    assert_eq!(slider.prices(), 3..=6);
    println!(
        "Quay Dispatch: ramp 4, unchanged routes at {:?}",
        slider.prices()
    );
    for toll in [4, 2, 3, 6, 7] {
        let mut edited = grid.clone();
        edited.set_traversal_cost(ramp, toll).unwrap();
        let west_path = fresh(&edited, west, depot).unwrap();
        let east_path = fresh(&edited, east, depot).unwrap();
        match slider.preview(NonZeroUsize::new(toll).unwrap()) {
            Ok(view) => {
                assert_eq!(view.query(west).unwrap().as_ref(), Some(&west_path));
                assert_eq!(view.query(east).unwrap().as_ref(), Some(&east_path));
                assert_eq!(view.price(ramp), Ok(Some(1)));
                assert_eq!(view.price(depot), Ok(Some(0)));
                println!("{toll}: keep both");
            }
            Err(start) => {
                assert_eq!(start, if toll == 2 { east } else { west });
                println!("{toll}: switch at ({},{})", start.x, start.y);
            }
        }
        for (pier, path) in [("west", west_path), ("east", east_path)] {
            let ids: Vec<_> = path
                .steps()
                .iter()
                .map(|&p| grid.index_of(p).unwrap())
                .collect();
            println!(
                "  {pier} cost={} route={ids:?} crane={}",
                path.cost(),
                path.steps().contains(&ramp)
            );
        }
    }
}

#[test]
fn representable_is_not_connected() {
    let mut grid = Grid::try_from_rows(["111#1"]).unwrap();
    let [start, door, goal, wall, island] = [0, 1, 2, 3, 4].map(|i| grid.point_from_index(i));
    let bad = Point::new(usize::MAX, 0);
    for old in [1, usize::MAX - 1, usize::MAX] {
        grid.set_traversal_cost(door, old).unwrap();
        let map = TollWindows::new(&grid, goal).unwrap();
        let slider = map.slider(door).unwrap();
        let max = usize::MAX;
        assert_eq!(
            slider.prices(),
            if old == max { max..=max } else { 1..=max - 1 }
        );
        for price in [max, 1, max - 1] {
            match slider.preview(NonZeroUsize::new(price).unwrap()) {
                Ok(view) => {
                    assert_eq!(view.price(start), Ok(price.checked_add(1)));
                    assert_eq!(view.query(island), Ok(None));
                    for point in [bad, wall] {
                        assert_eq!(
                            view.query(point),
                            Err(GridSearchError::InvalidStart { point })
                        );
                    }
                }
                Err(who) => assert_eq!(who, start),
            }
        }
        assert_eq!(map.slider(island).unwrap().prices(), 1..=max);
        for point in [bad, wall] {
            assert!(map.slider(point).is_none());
            assert_eq!(
                TollWindows::new(&grid, point).err(),
                Some(GridSearchError::InvalidGoal { point })
            );
        }
    }
}

#[test]
fn tied_bridge_changes_steps_at_unchanged_prices() {
    let mut grid = Grid::try_from_rows(["1112", "14#1", "12#1", "#1#1", "#111"]).unwrap();
    let (goal, door) = (Point::new(1, 0), Point::new(1, 1));
    let bridge = Point::new(2, 4);
    for (old, new) in [(4, 3), (3, 4)] {
        grid.set_traversal_cost(door, old).unwrap();
        let mut edited = grid.clone();
        edited.set_traversal_cost(door, new).unwrap();
        let map = TollWindows::new(&grid, goal).unwrap();
        let slider = map.slider(door).unwrap();
        let switch = slider
            .preview(NonZeroUsize::new(new).unwrap())
            .err()
            .unwrap();
        for start in (0..grid.cell_count())
            .map(|i| grid.point_from_index(i))
            .filter(|&p| grid.is_walkable(p))
        {
            let before = fresh(&grid, start, goal).unwrap();
            let after = fresh(&edited, start, goal).unwrap();
            assert_eq!(before.cost(), after.cost());
            if start == switch || start == bridge {
                assert_ne!(before.steps()[1], after.steps()[1]);
            }
        }
    }
}

// Two cheap lanes with a dear rung at every other step. So many limits share most of their way
// that some have to go on in jumps.
#[test]
fn long_lanes_keep_exact_limits() {
    let arrows = |grid: &Grid, goal| -> Vec<u8> {
        let codes = CanonicalAStarField::new(grid, goal).unwrap().arrows.codes;
        codes.iter().map(|code| code & ARROW).collect()
    };
    let mut grid = Grid::new(250, 5).unwrap();
    for i in 0..grid.cell_count() {
        let p = grid.point_from_index(i);
        if p.y != 2 || p.x == 0 {
            grid.set_traversal_cost(p, 1 + i * i % 7 % 3).unwrap();
        } else if p.x % 2 == 0 {
            grid.set_cell(p, crate::Cell::Blocked).unwrap();
        } else {
            grid.set_traversal_cost(p, 700 + i * i % 53).unwrap();
        }
    }
    let goal = Point::new(0, 2);
    let map = TollWindows::new(&grid, goal).unwrap();
    let before = arrows(&grid, goal);
    let mut edited = grid.clone();
    for door in (0..grid.cell_count()).map(|i| grid.point_from_index(i)) {
        let Some(slider) = map.slider(door) else {
            continue;
        };
        let prices = slider.prices();
        for toll in [*prices.start(), *prices.end()] {
            edited.set_traversal_cost(door, toll).unwrap();
            assert_eq!(arrows(&edited, goal), before, "{door:?} {toll}");
        }
        for toll in [prices.start() - 1, prices.end().saturating_add(1)] {
            let Some(toll) = NonZeroUsize::new(toll).filter(|toll| !prices.contains(&toll.get()))
            else {
                continue;
            };
            edited.set_traversal_cost(door, toll.get()).unwrap();
            let start = slider.preview(toll).err().unwrap();
            assert_ne!(
                fresh(&edited, start, goal).as_ref().map(Path::steps),
                fresh(&grid, start, goal).as_ref().map(Path::steps),
                "{door:?} {toll}"
            );
        }
        let old = grid.traversal_cost(door).unwrap();
        edited.set_traversal_cost(door, old).unwrap();
    }
}
