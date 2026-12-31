//! Compare Anya path lengths with four-way A* hop counts on open and walled
//! grids. Only the open queries require Theta* to match Anya's cost.

use condor_grid::{AStar, AnyAnglePathfinder, Anya, Pathfinder, Point, SearchRequest, ThetaStar};
use condor_harness::any_angle::load_any_angle_hand_authored_benchmark;

const MIN_FRACTION: f64 = 0.5;
const MIN_RELATIVE: f64 = 0.15;

fn assert_fraction_gate<T, F>(family: &str, items: &[T], mut predicate: F, detail: &str)
where
    F: FnMut(&T) -> bool,
{
    let wins = items.iter().filter(|item| predicate(item)).count();
    let ratio = if items.is_empty() {
        0.0
    } else {
        wins as f64 / items.len() as f64
    };
    assert!(
        ratio >= MIN_FRACTION,
        "{family} discrimination gate failed: {wins}/{} ({ratio:.2}) < {MIN_FRACTION} ({detail})",
        items.len(),
    );
}

#[test]
fn any_angle_pack_includes_story_lab_families() {
    let pack = load_any_angle_hand_authored_benchmark().expect("any-angle pack loads");
    assert!(pack.scenarios.len() >= 26);
    assert_eq!(
        pack.scenarios
            .iter()
            .filter(|s| s.family == "story-any-angle-open")
            .count(),
        16
    );
    assert_eq!(
        pack.scenarios
            .iter()
            .filter(|s| s.family == "story-any-angle-walls")
            .count(),
        8
    );
    assert!(pack.scenarios.iter().any(|s| s.width >= 64));
}

#[test]
fn any_angle_open_relative_shorter_than_four_way_astar() {
    let pack = load_any_angle_hand_authored_benchmark().expect("load");
    let open: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-any-angle-open")
        .collect();
    assert_eq!(open.len(), 16);
    for s in &open {
        let anya = Anya.search(&s.grid, s.request).expect("valid request");
        let theta = ThetaStar.search(&s.grid, s.request).expect("valid request");
        assert!(anya.is_found() && theta.is_found(), "{}", s.scenario_id);
        let anya_cost = anya.path().expect("anya cost").cost();
        let theta_cost = theta.path().expect("theta cost").cost();
        let start = Point::new(s.request.start.x as usize, s.request.start.y as usize);
        let goal = Point::new(s.request.goal.x as usize, s.request.goal.y as usize);
        let hops = AStar
            .search(&s.grid, SearchRequest::new(start, goal))
            .expect("valid request")
            .path()
            .expect("hops")
            .cost() as f64;
        assert!(
            anya_cost <= hops + 1e-6,
            "Anya cost {anya_cost} > hops {hops} on {}",
            s.scenario_id
        );
        assert!(
            (anya_cost - theta_cost).abs() <= 1e-3,
            "Anya vs Theta* cost mismatch on {}",
            s.scenario_id
        );
    }
    assert_fraction_gate(
        "story-any-angle-open",
        &open,
        |s| {
            let anya_cost = Anya
                .search(&s.grid, s.request)
                .expect("valid request")
                .path()
                .expect("anya")
                .cost();
            let start = Point::new(s.request.start.x as usize, s.request.start.y as usize);
            let goal = Point::new(s.request.goal.x as usize, s.request.goal.y as usize);
            let hops = AStar
                .search(&s.grid, SearchRequest::new(start, goal))
                .expect("valid request")
                .path()
                .expect("hops")
                .cost() as f64;
            hops > 0.0 && (hops - anya_cost) / hops >= MIN_RELATIVE
        },
        "Anya path cost <= hops and >=15% shorter than hop-count on >=50% of open queries",
    );
}

#[test]
fn any_angle_walls_structure_and_relative_shorter_than_hops() {
    let pack = load_any_angle_hand_authored_benchmark().expect("load");
    let walls: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-any-angle-walls")
        .collect();
    assert_eq!(walls.len(), 8);
    assert!(walls.iter().any(|s| {
        (0..s.height)
            .flat_map(|y| (0..s.width).map(move |x| (x, y)))
            .any(|(x, y)| !s.grid.is_walkable(Point::new(x, y)))
    }));
    for s in &walls {
        let anya = Anya.search(&s.grid, s.request).expect("valid request");
        let theta = ThetaStar.search(&s.grid, s.request).expect("valid request");
        assert!(anya.is_found() && theta.is_found(), "{}", s.scenario_id);
        let anya_cost = anya.path().expect("anya").cost();
        let start = Point::new(s.request.start.x as usize, s.request.start.y as usize);
        let goal = Point::new(s.request.goal.x as usize, s.request.goal.y as usize);
        let hops = AStar
            .search(&s.grid, SearchRequest::new(start, goal))
            .expect("valid request")
            .path()
            .expect("hops")
            .cost() as f64;
        assert!(
            anya_cost <= hops + 1e-6,
            "Anya cost {anya_cost} > hops {hops} on wall scenario {}",
            s.scenario_id
        );
    }
    assert_fraction_gate(
        "story-any-angle-walls",
        &walls,
        |s| {
            let anya_cost = Anya
                .search(&s.grid, s.request)
                .expect("valid request")
                .path()
                .expect("anya")
                .cost();
            let start = Point::new(s.request.start.x as usize, s.request.start.y as usize);
            let goal = Point::new(s.request.goal.x as usize, s.request.goal.y as usize);
            let hops = AStar
                .search(&s.grid, SearchRequest::new(start, goal))
                .expect("valid request")
                .path()
                .expect("hops")
                .cost() as f64;
            hops > 0.0 && (hops - anya_cost) / hops >= MIN_RELATIVE
        },
        "Anya path cost >=15% shorter than hop-count on >=50% of wall queries",
    );
}
