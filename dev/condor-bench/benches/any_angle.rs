//! Criterion lane: online any-angle solvers (Theta*, Lazy Theta*, Anya).

use std::hint::black_box;

use condor::{AnyAnglePathfinder, Anya, LazyThetaStar, ThetaStar};
use condor_bench::any_angle_packs::{
    load_any_angle_generated_benchmark, load_any_angle_hand_authored_benchmark,
};
use condor_harness::any_angle::AnyAngleBenchmarkScenario;
use criterion::{Criterion, criterion_group, criterion_main};

fn any_angle(c: &mut Criterion) {
    let pack = load_any_angle_hand_authored_benchmark().expect("any-angle pack");
    benchmark(c, &pack.scenarios, ThetaStar);
    benchmark(c, &pack.scenarios, LazyThetaStar);
    benchmark(c, &pack.scenarios, Anya);
    if std::env::var("CONDOR_BENCH_PACKS").map_or(true, |raw| {
        raw.split(',')
            .map(str::trim)
            .any(|value| value == "any-angle-v1" || value == "all")
    }) {
        let pack = load_any_angle_generated_benchmark().expect("any-angle v1 pack");
        benchmark(c, &pack.scenarios, Anya);
    }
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

criterion_group!(benches, any_angle);
criterion_main!(benches);
