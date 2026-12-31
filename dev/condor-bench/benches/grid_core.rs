//! Static grid searches on preloaded scenario packs. Each query iteration
//! runs one search and reads the cost and visit count. On the atlas pack,
//! `hpa-star` reuses a prepared grid; `hpa-star-preprocess` separately times
//! building and dropping that grid with a cluster side length of 10 cells.

use std::hint::black_box;

use condor::{
    AStar, Bfs, BidirectionalBfs, Dijkstra, HPAStarBuilder, HierarchicalGridBuilder,
    JumpPointSearch, Pathfinder, PreparedHierarchicalGrid, RectangularSymmetryReduction,
};
use condor_harness::benchmark_scenario_pack::{BenchmarkScenarioPack, ScenarioPackKind};
use criterion::{Criterion, criterion_group, criterion_main};

fn enabled(pack: &str) -> bool {
    std::env::var("CONDOR_BENCH_PACKS").map_or(true, |raw| {
        raw.split(',')
            .map(str::trim)
            .any(|value| value == pack || value == "all")
    })
}

fn grid_core(c: &mut Criterion) {
    if enabled("uniform") {
        let pack = ScenarioPackKind::Uniform.load().expect("uniform pack");
        benchmark(c, &pack, Bfs);
        benchmark(c, &pack, AStar);
        benchmark(c, &pack, BidirectionalBfs);
        benchmark(c, &pack, JumpPointSearch);
        benchmark(c, &pack, RectangularSymmetryReduction);
    }
    if enabled("weighted") {
        let pack = ScenarioPackKind::Weighted.load().expect("weighted pack");
        benchmark(c, &pack, Dijkstra);
        benchmark(c, &pack, AStar);
    }
    if enabled("community") {
        let pack = ScenarioPackKind::CommunityDerived
            .load()
            .expect("community pack");
        benchmark(c, &pack, Bfs);
        benchmark(c, &pack, AStar);
        benchmark(c, &pack, BidirectionalBfs);
        benchmark(c, &pack, JumpPointSearch);
        benchmark(c, &pack, RectangularSymmetryReduction);
    }
    if enabled("atlas") {
        let pack = ScenarioPackKind::Atlas.load().expect("atlas pack");
        benchmark(c, &pack, Bfs);
        benchmark(c, &pack, AStar);
        benchmark_hpa(c, &pack);
    }
}

fn benchmark<P: Pathfinder + Copy>(c: &mut Criterion, pack: &BenchmarkScenarioPack, pathfinder: P) {
    for scenario in &pack.scenarios {
        c.bench_function(&scenario.benchmark_id(pathfinder.name()), |bencher| {
            bencher.iter(|| {
                let result = pathfinder
                    .search(black_box(&scenario.grid), black_box(scenario.request))
                    .expect("valid request");
                black_box((result.cost(), result.stats().visited_nodes));
            })
        });
    }
}

fn benchmark_hpa(c: &mut Criterion, pack: &BenchmarkScenarioPack) {
    let builder = HPAStarBuilder::new(10).expect("positive cluster size");
    for scenario in &pack.scenarios {
        c.bench_function(
            &format!("hpa-star-preprocess/{}", scenario.benchmark_path),
            |bencher| {
                bencher.iter(|| {
                    black_box(
                        builder
                            .preprocess(black_box(&scenario.grid))
                            .expect("valid grid"),
                    );
                })
            },
        );
        let prepared = builder.preprocess(&scenario.grid).expect("valid grid");
        c.bench_function(&scenario.benchmark_id("hpa-star"), |bencher| {
            bencher.iter(|| {
                let result = prepared
                    .search(black_box(scenario.request))
                    .expect("valid request");
                black_box((result.cost(), result.stats().visited_nodes));
            })
        });
    }
}

criterion_group!(benches, grid_core);
criterion_main!(benches);
