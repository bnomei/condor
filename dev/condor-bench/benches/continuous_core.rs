//! Visibility graph and topological fracture search on the core polygon scenes.
//! Each iteration includes one search with scene validation, any spatial index
//! construction, and reads of cost and visit count. Pack loading is untimed.

use std::hint::black_box;

use condor::{
    PolygonPathfinder, TopologicalFractureSearch, VisibilityGraph,
    polygonal::{PolygonSceneFixture, load_polygon_scene_pack},
};
use criterion::{Criterion, criterion_group, criterion_main};

fn continuous_core(c: &mut Criterion) {
    let pack = load_polygon_scene_pack().expect("continuous pack");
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

criterion_group!(benches, continuous_core);
criterion_main!(benches);
