use std::hint::black_box;

use condor::{
    AStar, Bfs, BidirectionalBfs, JumpPointSearch, Pathfinder, RectangularSymmetryReduction,
};
use criterion::{Criterion, criterion_group, criterion_main};
mod scenario_pack;

fn benchmark_baseline(c: &mut Criterion) {
    let pack = scenario_pack::load_scenario_pack().expect("scenario pack should load");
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
        assert_eq!(scenario.cost_model, "uniform");
        assert!(!scenario.benchmark_reason.trim().is_empty());
    }

    benchmark_pathfinder(c, &pack.scenarios, Bfs);
    benchmark_pathfinder(c, &pack.scenarios, AStar);
    benchmark_pathfinder(c, &pack.scenarios, BidirectionalBfs);
    benchmark_pathfinder(c, &pack.scenarios, JumpPointSearch);
    benchmark_pathfinder(c, &pack.scenarios, RectangularSymmetryReduction);
}

fn benchmark_pathfinder<P: Pathfinder + Copy>(
    c: &mut Criterion,
    scenarios: &[scenario_pack::BenchmarkScenario],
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

criterion_group!(benches, benchmark_baseline);
criterion_main!(benches);
