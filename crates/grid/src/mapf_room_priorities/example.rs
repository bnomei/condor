use super::*;
use crate::Cell;

// Full: retained bay a, final vacancy h; R/r mark the door respectively.
// Empty: g bay, b transit. # is a wall. Cell ids include walls.
fn room(map: &str) -> Room {
    let width = map.split('/').next().unwrap().len();
    let mut grid = Grid::new(width, map.split('/').count()).unwrap();
    let mut packed = Vec::new();
    let mut bays = Vec::new();
    let mut door = None;
    for line in map.split('/') {
        assert_eq!(width, line.len());
        for c in line.chars() {
            let v = packed.len();
            if c == '#' {
                grid.set_cell(grid.point_from_index(v), Cell::Blocked)
                    .unwrap();
            }
            if matches!(c, 'r' | 'R') {
                assert!(door.replace(v).is_none());
            }
            packed.push(matches!(c, 'h' | 'r' | 'a' | 'R'));
            bays.push(matches!(c, 'g' | 'a' | 'R').then_some(Bay {
                weight: 1,
                due: usize::MAX,
            }));
        }
    }
    Room {
        grid,
        door: door.unwrap(),
        packed,
        bays,
    }
}

#[test]
fn dispatch_example() {
    for (map, urgent, minimum, free) in [
        ("hrgg", Some(2), (0, 202, 4), (0, 202, 4)),
        ("hrbgg/##bbb", Some(3), (0, 303, 6), (0, 206, 8)),
        ("#g#/#g#/aRa/a#a/hah", None, (8, 4, 9), (7, 4, 11)),
        (
            "#######h/haaRaaaa/###g###h/###g####/###g####",
            None,
            (17, 9, 19),
            (17, 9, 19),
        ),
        ("aRb", None, (0, 0, 0), (0, 0, 0)),
    ] {
        let mut depot = room(map);
        if let Some(v) = urgent {
            depot.bays[v].as_mut().unwrap().weight = 100;
        }
        for (mode, expected) in [(Movement::Minimum, minimum), (Movement::Free, free)] {
            let answer = depot.solve(mode).unwrap().unwrap();
            let metrics = (answer.inside, answer.outside, answer.moves);
            println!("{map} {mode:?}: (inside, outside, moves)={metrics:?}");
            for path in answer.plan.agent_paths {
                let cells: Vec<_> = path
                    .positions
                    .iter()
                    .map(|&p| depot.grid.index_of(p).unwrap())
                    .collect();
                println!("  {}: {cells:?}", path.agent_id);
            }
            assert_eq!(metrics, expected);
        }
    }
}

#[test]
fn detour_meets_the_date_only_with_enough_slack() {
    let mut depot = room("hrbgg/##bbb");
    depot.bays[3].as_mut().unwrap().due = 2;
    depot.bays[4].as_mut().unwrap().due = 6;
    assert!(depot.solve(Movement::Minimum).unwrap().is_none());
    assert_eq!(depot.solve(Movement::Free).unwrap().unwrap().outside, 8);
    depot.bays[4].as_mut().unwrap().due = 5;
    assert!(depot.solve(Movement::Free).unwrap().is_none());
}
