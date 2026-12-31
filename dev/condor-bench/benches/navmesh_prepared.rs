//! Separate build and query timings for Polyanya and prepared TRA* variants.
//! On a preloaded mesh, `-preprocess` builds and drops one prepared map per
//! iteration. Query iterations repeat one request on the same prepared map,
//! including any query-time cache work and reads of cost and visit count.

use std::hint::black_box;

use condor::{
    PolyanyaBuilder, PreparedNavmeshBuilder, PreparedPolyanya, PreparedTRAStar,
    PreparedTRAStarPortalTransitionCache, PreparedTRAStarWaypointDatabaseAdaptiveLru,
    PreparedTRAStarWaypointDatabaseCostAwareEviction,
    PreparedTRAStarWaypointDatabaseFixedAdmissionThreshold,
    PreparedTRAStarWaypointDatabaseFixedDemotionRule,
    PreparedTRAStarWaypointDatabaseFixedPromotionRule, PreparedTRAStarWaypointDatabaseLazyQuery,
    PreparedTRAStarWaypointDatabasePolicyProfile, PreparedTRAStarWaypointDatabaseStatic,
    PreparedTRAStarWaypointDatabaseTwoTierLru, TRAStarBuilder, TRAStarPortalTransitionCacheBuilder,
    TRAStarWaypointDatabaseAdaptiveLruBuilder, TRAStarWaypointDatabaseCostAwareEvictionBuilder,
    TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder,
    TRAStarWaypointDatabaseFixedDemotionRuleBuilder,
    TRAStarWaypointDatabaseFixedPromotionRuleBuilder, TRAStarWaypointDatabaseLazyQueryBuilder,
    TRAStarWaypointDatabasePolicyProfileBuilder, TRAStarWaypointDatabaseStaticBuilder,
    TRAStarWaypointDatabaseTwoTierLruBuilder,
};
use condor_bench::navmesh::{NavmeshBenchmarkScenario, load_navmesh_benchmark_pack};
use criterion::{Criterion, criterion_group, criterion_main};

fn navmesh_prepared(c: &mut Criterion) {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack");
    benchmark(c, &pack.scenarios, PolyanyaBuilder);
    benchmark(c, &pack.scenarios, TRAStarBuilder);
    benchmark(c, &pack.scenarios, TRAStarPortalTransitionCacheBuilder);
    benchmark(c, &pack.scenarios, TRAStarWaypointDatabaseStaticBuilder);
    benchmark(c, &pack.scenarios, TRAStarWaypointDatabaseLazyQueryBuilder);
    benchmark(
        c,
        &pack.scenarios,
        TRAStarWaypointDatabaseAdaptiveLruBuilder,
    );
    benchmark(c, &pack.scenarios, TRAStarWaypointDatabaseTwoTierLruBuilder);
    benchmark(
        c,
        &pack.scenarios,
        TRAStarWaypointDatabaseCostAwareEvictionBuilder,
    );
    benchmark(
        c,
        &pack.scenarios,
        TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder,
    );
    benchmark(
        c,
        &pack.scenarios,
        TRAStarWaypointDatabaseFixedDemotionRuleBuilder,
    );
    benchmark(
        c,
        &pack.scenarios,
        TRAStarWaypointDatabaseFixedPromotionRuleBuilder,
    );
    benchmark(
        c,
        &pack.scenarios,
        TRAStarWaypointDatabasePolicyProfileBuilder::default(),
    );
}

fn benchmark<B>(c: &mut Criterion, scenarios: &[NavmeshBenchmarkScenario], builder: B)
where
    B: PreparedNavmeshBuilder + Copy,
    B::Map: PreparedSearch,
{
    for scenario in scenarios {
        c.bench_function(
            &format!("{}-preprocess/{}", builder.name(), scenario.benchmark_path),
            |bencher| {
                bencher.iter(|| {
                    black_box(
                        builder
                            .preprocess(black_box(&scenario.navmesh))
                            .expect("valid navmesh"),
                    );
                })
            },
        );
        let prepared = builder
            .preprocess(&scenario.navmesh)
            .expect("valid navmesh");
        c.bench_function(&scenario.benchmark_id(builder.name()), |bencher| {
            bencher.iter(|| {
                let result = prepared
                    .search(black_box(scenario.query))
                    .expect("prepared benchmark navmesh request should be valid");
                black_box((result.cost(), result.stats().visited_nodes));
            })
        });
    }
}

trait PreparedSearch {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult;
}
macro_rules! prepared_search { ($($type:ty),+ $(,)?) => { $(impl PreparedSearch for $type { fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult { self.search(query) } })+ }; }
prepared_search!(
    PreparedPolyanya,
    PreparedTRAStar,
    PreparedTRAStarPortalTransitionCache,
    PreparedTRAStarWaypointDatabaseStatic,
    PreparedTRAStarWaypointDatabaseLazyQuery,
    PreparedTRAStarWaypointDatabaseAdaptiveLru,
    PreparedTRAStarWaypointDatabaseTwoTierLru,
    PreparedTRAStarWaypointDatabaseCostAwareEviction,
    PreparedTRAStarWaypointDatabaseFixedAdmissionThreshold,
    PreparedTRAStarWaypointDatabaseFixedDemotionRule,
    PreparedTRAStarWaypointDatabaseFixedPromotionRule,
    PreparedTRAStarWaypointDatabasePolicyProfile
);

criterion_group!(benches, navmesh_prepared);
criterion_main!(benches);
