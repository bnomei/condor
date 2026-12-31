//! Online Theta*, Lazy Theta* and Anya searches on the v2 promotion corpus.
//! Each iteration runs one public search and reads the cost and visit count.
//! Loading the grid is untimed; Anya's per-query visibility search is timed.

use std::hint::black_box;

use condor::{AnyAnglePathfinder, Anya, LazyThetaStar, ThetaStar};
use condor_harness::any_angle::{AnyAngleBenchmarkScenario, load_any_angle_baseline_corpus_v2};
use criterion::{Criterion, criterion_group, criterion_main};

fn any_angle_promotion(c: &mut Criterion) {
    let pack = load_any_angle_baseline_corpus_v2().expect("any-angle v2 corpus");
    benchmark(c, &pack.scenarios, ThetaStar);
    benchmark(c, &pack.scenarios, LazyThetaStar);
    benchmark(c, &pack.scenarios, Anya);
}

fn benchmark<P: AnyAnglePathfinder + Copy>(
    c: &mut Criterion,
    scenarios: &[AnyAngleBenchmarkScenario],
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

criterion_group!(benches, any_angle_promotion);
criterion_main!(benches);
