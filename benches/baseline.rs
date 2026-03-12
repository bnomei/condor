use std::hint::black_box;

use condor::{
    AStar, Bfs, BidirectionalBfs, Dijkstra, JumpPointSearch, Pathfinder,
    RectangularSymmetryReduction,
    benchmark_scenario_pack::{self, BenchmarkScenarioPack, ScenarioPackKind},
};
use criterion::{Criterion, criterion_group, criterion_main};

fn benchmark_baseline(c: &mut Criterion) {
    let uniform_pack = ScenarioPackKind::Uniform
        .load()
        .expect("uniform scenario pack should load");
    validate_pack(&uniform_pack, "uniform");
    benchmark_pathfinder(c, &uniform_pack.scenarios, Bfs);
    benchmark_pathfinder(c, &uniform_pack.scenarios, AStar);
    benchmark_pathfinder(c, &uniform_pack.scenarios, BidirectionalBfs);
    benchmark_pathfinder(c, &uniform_pack.scenarios, JumpPointSearch);
    benchmark_pathfinder(c, &uniform_pack.scenarios, RectangularSymmetryReduction);

    let weighted_pack = ScenarioPackKind::Weighted
        .load()
        .expect("weighted scenario pack should load");
    validate_pack(&weighted_pack, "weighted");
    benchmark_pathfinder(c, &weighted_pack.scenarios, Dijkstra);
    benchmark_pathfinder(c, &weighted_pack.scenarios, AStar);
}

fn benchmark_pathfinder<P: Pathfinder + Copy>(
    c: &mut Criterion,
    scenarios: &[benchmark_scenario_pack::BenchmarkScenario],
    pathfinder: P,
) {
    for scenario in scenarios {
        let benchmark_id = scenario.benchmark_id(pathfinder.name());
        c.bench_function(&benchmark_id, |bencher| {
            bencher.iter(|| {
                let result =
                    pathfinder.search(black_box(&scenario.grid), black_box(scenario.request));
                black_box((result.stats.path_cost, result.stats.visited_nodes));
            });
        });
    }
}

fn validate_pack(pack: &BenchmarkScenarioPack, expected_cost_model: &str) {
    assert_eq!(
        pack.format_version, 1,
        "unexpected scenario-pack format version"
    );
    assert!(
        !pack.pack_id.trim().is_empty(),
        "scenario-pack id should not be empty"
    );

    for scenario in &pack.scenarios {
        assert!(!scenario.scenario_id.trim().is_empty());
        assert!(!scenario.family.trim().is_empty());
        assert!(!scenario.slice.trim().is_empty());
        assert_eq!(scenario.grid.width(), scenario.width);
        assert_eq!(scenario.grid.height(), scenario.height);
        assert_eq!(scenario.movement_model, "4-way");
        assert_eq!(scenario.cost_model, expected_cost_model);
        assert!(!scenario.benchmark_reason.trim().is_empty());
    }
}

criterion_group!(benches, benchmark_baseline);
criterion_main!(benches);
