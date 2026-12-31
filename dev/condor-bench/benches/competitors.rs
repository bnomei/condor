//! Four-way grid searches in Condor and `pathfinding` on Moving AI `dao/arena2`.
//!
//! One iteration solves all 910 routes, builds and drops each full path, and
//! sums the costs. Both BFS variants and A* use unit costs; Dijkstra charges
//! 1–4 per entered cell. Condor validates requests during search. The timed
//! `pathfinding` adapter converts endpoints to padded indices and iterates
//! over four neighbors without allocating a successor list. Map construction,
//! route parsing and pairwise cost checks are untimed. Tied paths may differ.

use std::{hint::black_box, time::Duration};

use condor::{AStar, Bfs, BidirectionalBfs, Dijkstra, Grid, Pathfinder, Point, SearchRequest};
use criterion::{Criterion, SamplingMode, criterion_group, criterion_main};
use pathfinding::prelude::{astar, bfs, bfs_bidirectional, dijkstra};

const MAP: &str = include_str!("../fixtures/grid/moving-ai/arena2.map");
const ROUTES: &str = include_str!("../fixtures/grid/moving-ai/arena2.map.scen");

/// Condor's grid and the corresponding padded entry costs for `pathfinding`.
struct Map {
    grid: Grid,
    /// Entry cost per cell, 0 when blocked, with a blocked border around the map.
    costs: Vec<usize>,
    stride: usize,
}

impl Map {
    fn new(cost_at: impl Fn(usize, usize) -> usize) -> Self {
        let rows: Vec<String> = MAP
            .lines()
            .skip(4)
            .enumerate()
            .map(|(y, row)| {
                row.chars()
                    .enumerate()
                    .map(|(x, terrain)| match terrain {
                        '.' => char::from_digit(cost_at(x, y) as u32, 10).expect("one digit"),
                        _ => '#',
                    })
                    .collect()
            })
            .collect();
        let grid = Grid::try_from_rows(&rows).expect("rectangular map");

        let stride = rows[0].len() + 2;
        let mut costs = vec![0; stride * (rows.len() + 2)];
        for y in 0..rows.len() {
            for x in 0..rows[0].len() {
                costs[(y + 1) * stride + x + 1] =
                    grid.traversal_cost(Point::new(x, y)).unwrap_or(0);
            }
        }
        Self {
            grid,
            costs,
            stride,
        }
    }

    fn node(&self, point: Point) -> usize {
        (point.y + 1) * self.stride + point.x + 1
    }

    fn successors(&self, &node: &usize) -> impl Iterator<Item = (usize, usize)> + use<'_> {
        [node - self.stride, node - 1, node + 1, node + self.stride]
            .into_iter()
            .map(|next| (next, self.costs[next]))
            .filter(|&(_, cost)| cost != 0)
    }

    fn neighbors(&self, node: &usize) -> impl Iterator<Item = usize> + use<'_> {
        self.successors(node).map(|(next, _)| next)
    }

    fn manhattan(&self, a: usize, b: usize) -> usize {
        (a % self.stride).abs_diff(b % self.stride) + (a / self.stride).abs_diff(b / self.stride)
    }

    fn condor(&self, solver: impl Pathfinder, request: SearchRequest) -> usize {
        black_box(solver.search(&self.grid, request).expect("valid route"))
            .cost()
            .expect("reachable goal")
    }
}

fn routes() -> Vec<SearchRequest> {
    ROUTES
        .lines()
        .skip(1)
        .map(|line| {
            let mut fields = line
                .split_whitespace()
                .skip(4)
                .map(|field| field.parse().expect("cell coordinate"));
            let mut point = || Point::new(fields.next().expect("x"), fields.next().expect("y"));
            SearchRequest::new(point(), point())
        })
        .collect()
}

fn compare(
    c: &mut Criterion,
    algorithm: &str,
    routes: &[SearchRequest],
    condor: impl Fn(SearchRequest) -> usize,
    pathfinding: impl Fn(SearchRequest) -> usize,
) {
    for &route in routes {
        assert_eq!(condor(route), pathfinding(route), "{algorithm}: {route:?}");
    }
    let mut group = c.benchmark_group(algorithm);
    group
        .sample_size(10)
        .measurement_time(Duration::from_secs(10))
        .sampling_mode(SamplingMode::Flat);
    group.bench_function("condor", |bencher| {
        bencher.iter(|| {
            routes
                .iter()
                .map(|&route| condor(black_box(route)))
                .sum::<usize>()
        });
    });
    group.bench_function("pathfinding", |bencher| {
        bencher.iter(|| {
            routes
                .iter()
                .map(|&route| pathfinding(black_box(route)))
                .sum::<usize>()
        });
    });
    group.finish();
}

fn competitors(c: &mut Criterion) {
    let routes = routes();
    let unit = Map::new(|_, _| 1);
    // 8x8 terrain patches that cost 1 to 4 to enter.
    let terrain = Map::new(|x, y| 1 + (x / 8 + y / 8) % 4);

    compare(
        c,
        "bfs",
        &routes,
        |route| unit.condor(Bfs, route),
        |route| {
            let goal = unit.node(route.goal);
            let path = bfs(
                &unit.node(route.start),
                |node| unit.neighbors(node),
                |&node| node == goal,
            );
            black_box(path).expect("reachable goal").len() - 1
        },
    );
    compare(
        c,
        "bidirectional-bfs",
        &routes,
        |route| unit.condor(BidirectionalBfs, route),
        |route| {
            let path = bfs_bidirectional(
                &unit.node(route.start),
                &unit.node(route.goal),
                |node| unit.neighbors(node),
                |node| unit.neighbors(node),
            );
            black_box(path).expect("reachable goal").len() - 1
        },
    );
    compare(
        c,
        "astar",
        &routes,
        |route| unit.condor(AStar, route),
        |route| {
            let goal = unit.node(route.goal);
            let path = astar(
                &unit.node(route.start),
                |node| unit.successors(node),
                |&node| unit.manhattan(node, goal),
                |&node| node == goal,
            );
            black_box(path).expect("reachable goal").1
        },
    );
    compare(
        c,
        "dijkstra-weighted",
        &routes,
        |route| terrain.condor(Dijkstra, route),
        |route| {
            let goal = terrain.node(route.goal);
            let path = dijkstra(
                &terrain.node(route.start),
                |node| terrain.successors(node),
                |&node| node == goal,
            );
            black_box(path).expect("reachable goal").1
        },
    );
}

criterion_group!(benches, competitors);
criterion_main!(benches);
