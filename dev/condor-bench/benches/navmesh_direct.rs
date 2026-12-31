//! One-shot Polyanya, channel search and TA* queries on preloaded navmeshes.
//! Each iteration includes endpoint lookup, any index built by the search,
//! routing, and reads of the result's cost and visit count.

use std::hint::black_box;

use condor::{ChannelSearch, NavmeshPathfinder, Polyanya, TAStar};
use condor_bench::navmesh::{NavmeshBenchmarkScenario, load_navmesh_benchmark_pack};
use criterion::{Criterion, criterion_group, criterion_main};

fn navmesh_direct(c: &mut Criterion) {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack");
    benchmark(c, &pack.scenarios, Polyanya);
    benchmark(c, &pack.scenarios, ChannelSearch);
    benchmark(c, &pack.scenarios, TAStar);
}

fn benchmark<P: NavmeshPathfinder + Copy>(
    c: &mut Criterion,
    scenarios: &[NavmeshBenchmarkScenario],
    pathfinder: P,
) {
    for scenario in scenarios {
        c.bench_function(&scenario.benchmark_id(pathfinder.name()), |bencher| {
            bencher.iter(|| {
                let result = pathfinder
                    .search(black_box(&scenario.navmesh), black_box(scenario.query))
                    .expect("valid request");
                black_box((result.cost(), result.stats().visited_nodes));
            })
        });
    }
}

criterion_group!(benches, navmesh_direct);
criterion_main!(benches);
