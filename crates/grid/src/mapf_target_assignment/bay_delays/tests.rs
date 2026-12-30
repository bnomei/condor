use super::{BayDelayError as Issue, BayDelays as Shift, Grid, Point};

fn show(job: &Shift<'_>, names: &[&str], due: &[usize]) -> Option<Vec<usize>> {
    let answer = job.rescue(due).unwrap();
    println!(
        "bays={names:?} due={due:?} H={} D={}",
        job.horizon, job.minimum
    );
    let Some(rescue) = answer else {
        println!("  no rescue");
        return None;
    };
    let later: Vec<_> = rescue.delayed.iter().map(|&i| names[i]).collect();
    println!("  postpone={later:?} moves={}", rescue.moves);
    for path in rescue.plan.agent_paths {
        let row: Vec<_> = path
            .positions
            .iter()
            .map(|&p| job.grid.index_of(p).unwrap())
            .collect();
        let bay = job
            .bays
            .iter()
            .position(|&p| p == path.positions[job.horizon])
            .unwrap();
        println!("  cart {}: {row:?} -> {}", path.agent_id, names[bay]);
    }
    Some(rescue.delayed)
}

#[test]
fn loading_shift() {
    // Six usable cells. All three carts need different times through C.
    let hub = Grid::try_from_rows(["##.#", "....", "##.#"]).unwrap();
    let starts = [5, 4, 2].map(|u| hub.point_from_index(u));
    let bays = [6, 7, 10].map(|u| hub.point_from_index(u));
    let job = Shift::prepare(&hub, &starts, &bays, 4).unwrap();
    let names = ["C", "E", "S"];
    assert_eq!(job.minimum, 6);
    assert_eq!(show(&job, &names, &[2, 1, 3]), Some(vec![0, 1]));
    let tie = show(&job, &names, &[2, 2, 2]).unwrap();
    assert!(tie == [0, 1] || tie == [0, 2]);
    assert_eq!(show(&job, &names, &[1, 2, 4]), None);
    assert_eq!(show(&job, &names, &[3, 2, 3]), Some(vec![]));

    // The remote bay R2 can admit a visitor before its final occupant parks.
    let yard = Grid::try_from_rows([
        "#######", "#######", "#######", "####.##", "##.....", "#...#.#", "###.#.#", "#####.#",
    ])
    .unwrap();
    let starts = [32, 31, 30, 40, 47, 54, 37, 36].map(|u| yard.point_from_index(u));
    let bays = [32, 33, 38, 34, 40, 47, 45, 37].map(|u| yard.point_from_index(u));
    let job = Shift::prepare(&yard, &starts, &bays, 2).unwrap();
    let names = ["G", "W", "Z", "Y", "R", "E", "Zleaf", "R2"];
    assert_eq!(job.minimum, 11);
    assert_eq!(show(&job, &names, &[2, 2, 2, 2, 1, 1, 2, 1]), Some(vec![7]));
    assert_eq!(
        show(&job, &names, &[2, 2, 2, 2, 1, 1, 2, 0]),
        Some(vec![4, 5, 7])
    );
}

#[test]
fn a_tick_zero_visitor_can_leave_and_be_followed() {
    let grid = Grid::try_from_rows([".9.."]).unwrap();
    let starts = [1, 0].map(|u| grid.point_from_index(u));
    let bays = [1, 3].map(|u| grid.point_from_index(u));
    let job = Shift::prepare(&grid, &starts, &bays, 2).unwrap();
    let answer = job.rescue(&[0, 2]).unwrap().unwrap();
    assert_eq!(answer.delayed, [0]);
    assert_eq!(answer.moves, 3);
    for (path, expected) in answer.plan.agent_paths.iter().zip([[1, 2, 3], [0, 1, 1]]) {
        assert_eq!(path.positions, expected.map(|u| grid.point_from_index(u)));
    }
    assert!(job.rescue(&[0, 0]).unwrap().is_none());
    let still = Shift::prepare(&grid, &starts, &starts, 0).unwrap();
    assert!(
        still
            .rescue(&[0, usize::MAX])
            .unwrap()
            .unwrap()
            .delayed
            .is_empty()
    );
    assert_eq!(still.rescue(&[0]).unwrap_err(), Issue::Invalid);
}

#[test]
fn a_one_unit_flow_shortfall_can_require_every_bay() {
    let grid = Grid::new(5, 1).unwrap();
    let line = [0, 1, 2, 3, 4].map(|u| grid.point_from_index(u));
    let job = Shift::prepare(&grid, &line[..4], &line[1..], 1).unwrap();
    assert_eq!(job.rescue(&[0; 4]).unwrap().unwrap().delayed, [0, 1, 2, 3]);
    let short = Shift::prepare(&grid, &line[..4], &line[1..], 0).unwrap();
    assert!(short.rescue(&[usize::MAX; 4]).unwrap().is_none());
}

#[test]
fn invalid_unbalanced_and_unknown_are_distinct() {
    let grid = Grid::try_from_rows([".#."]).unwrap();
    let [a, wall, b] = [0, 1, 2].map(|u| grid.point_from_index(u));
    let check = |s: &[Point], g: &[Point], h| Shift::prepare(&grid, s, g, h).err();
    assert_eq!(check(&[a], &[], 0), Some(Issue::Invalid));
    assert_eq!(check(&[a, a], &[a, b], 1), Some(Issue::Invalid));
    assert_eq!(check(&[a, b], &[b, b], 1), Some(Issue::Invalid));
    assert_eq!(check(&[a], &[wall], 1), Some(Issue::Invalid));
    assert_eq!(
        check(&[Point::new(usize::MAX, 0)], &[a], 1),
        Some(Issue::Invalid)
    );
    assert_eq!(check(&[a], &[b], 1), Some(Issue::Unbalanced));
    assert_eq!(check(&[a], &[a], usize::MAX), Some(Issue::Limit));
    assert_eq!(check(&[a], &[a], Shift::MAX_SLOTS / 3), Some(Issue::Limit));
    let empty = Shift::prepare(&grid, &[], &[], 0).unwrap();
    assert_eq!(empty.rescue(&[]).unwrap().unwrap().moves, 0);
}
