//! Visibility graph and topological fracture search on the polygon stress pack.
//! Scenes load once. Each iteration times one search, including scene validation
//! and any spatial index construction, then reads its cost and visit count.

use std::hint::black_box;

use condor::{
    PolygonPathfinder, TopologicalFractureSearch, VisibilityGraph,
    polygonal::{PolygonSceneFixture, load_polygon_scene_stress_pack},
};
use criterion::{Criterion, criterion_group, criterion_main};

fn continuous_stress(c: &mut Criterion) {
    let pack = load_polygon_scene_stress_pack().expect("continuous stress pack");
    benchmark(c, &pack.scenes, VisibilityGraph);
    benchmark(c, &pack.scenes, TopologicalFractureSearch);
}

fn benchmark<P: PolygonPathfinder + Copy>(
    c: &mut Criterion,
    scenes: &[PolygonSceneFixture],
    pathfinder: P,
) {
    for scene in scenes {
        c.bench_function(&scene.benchmark_id(pathfinder.name()), |bencher| {
            bencher.iter(|| {
                let result = pathfinder
                    .search(black_box(&scene.scene), black_box(scene.request))
                    .expect("valid request");
                black_box((result.cost(), result.stats().visited_nodes));
            })
        });
    }
}

criterion_group!(benches, continuous_stress);
criterion_main!(benches);
