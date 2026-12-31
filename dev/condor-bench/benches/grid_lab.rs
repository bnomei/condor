//! Grid story benchmarks and opt-in specialist workloads. Story timings cover
//! one search plus cost and visit count reads, not pack loading or filtering.
//! The open-field stress family requires `CONDOR_STORY_STRESS=1`.

use std::hint::black_box;

use condor::{
    AStar, Bfs, BidirectionalBfs, Dijkstra, JumpPointSearch, Pathfinder,
    RectangularSymmetryReduction,
};
use condor_harness::benchmark_scenario_pack::{self, ScenarioPackKind};
use criterion::{Criterion, criterion_group, criterion_main};

#[path = "grid_lab/specialists.rs"]
mod specialists;

fn enabled(pack: &str) -> bool {
    std::env::var("CONDOR_BENCH_PACKS").map_or(true, |raw| {
        raw.split(',')
            .map(str::trim)
            .any(|value| value == pack || value == "all")
    })
}

fn grid_lab(c: &mut Criterion) {
    if enabled("story-grid") {
        let pack = ScenarioPackKind::StoryGridLab
            .load()
            .expect("story grid pack");
        let include_stress = std::env::var("CONDOR_STORY_STRESS").ok().as_deref() == Some("1");
        let scenarios: Vec<_> = pack
            .scenarios
            .iter()
            .filter(|scenario| include_stress || scenario.family != "story-open-field-stress")
            .collect();
        benchmark(c, &scenarios, Bfs);
        benchmark(c, &scenarios, AStar);
        benchmark(c, &scenarios, BidirectionalBfs);
        benchmark(c, &scenarios, JumpPointSearch);
        benchmark(c, &scenarios, RectangularSymmetryReduction);
    }
    if enabled("story-weighted") {
        let pack = ScenarioPackKind::StoryWeightedLab
            .load()
            .expect("story weighted pack");
        let scenarios: Vec<_> = pack.scenarios.iter().collect();
        benchmark(c, &scenarios, Dijkstra);
        benchmark(c, &scenarios, AStar);
    }
    // An unset pack filter enables both story packs, but not specialist sessions.
    if std::env::var_os("CONDOR_BENCH_PACKS").is_some() && enabled("specialists") {
        specialists::run(c);
    }
}

fn benchmark<P: Pathfinder + Copy>(
    c: &mut Criterion,
    scenarios: &[&benchmark_scenario_pack::BenchmarkScenario],
    pathfinder: P,
) {
    for scenario in scenarios {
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

criterion_group!(benches, grid_lab);
criterion_main!(benches);
