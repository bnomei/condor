use std::hint::black_box;

use condor::{
    AStar, AnyAnglePathfinder, Anya, Bfs, BidirectionalBfs, ChannelSearch, Dijkstra,
    HPAStarBuilder, HierarchicalGridBuilder, JumpPointSearch, LazyThetaStar, NavmeshPathfinder,
    Pathfinder, Polyanya, PolygonPathfinder, PreparedHierarchicalGrid, PreparedNavmeshBuilder,
    RectangularSymmetryReduction, TAStar, TRAStarBuilder, TRAStarPortalTransitionCacheBuilder,
    TRAStarWaypointDatabaseAdaptiveLruBuilder, TRAStarWaypointDatabaseCostAwareEvictionBuilder,
    TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder,
    TRAStarWaypointDatabaseFixedDemotionRuleBuilder,
    TRAStarWaypointDatabaseFixedPromotionRuleBuilder, TRAStarWaypointDatabaseLazyQueryBuilder,
    TRAStarWaypointDatabasePolicyProfileBuilder, TRAStarWaypointDatabaseStaticBuilder,
    TRAStarWaypointDatabaseTwoTierLruBuilder, ThetaStar, TopologicalFractureSearch,
    VisibilityGraph,
    any_angle::{
        AnyAngleBenchmarkPack, AnyAngleBenchmarkScenario, load_any_angle_benchmark_pack,
        load_any_angle_benchmark_pack_v1,
    },
    benchmark_scenario_pack::{self, BenchmarkScenarioPack, ScenarioPackKind},
    navmesh::{NavmeshBenchmarkPack, NavmeshBenchmarkScenario, load_navmesh_benchmark_pack},
    polygonal::{
        PolygonSceneFixture, PolygonScenePack, load_polygon_scene_pack,
        load_polygon_scene_stress_pack,
    },
};
use criterion::{Criterion, criterion_group, criterion_main};

/// Optional pack filter for targeted authority runs.
///
/// `CONDOR_BENCH_PACKS=continuous-stress,any-angle,story-grid,story-weighted,uniform,weighted,atlas,community,continuous,navmesh`
/// (comma-separated). When unset, all packs run (default full baseline).
fn bench_pack_enabled(pack: &str) -> bool {
    let Ok(raw) = std::env::var("CONDOR_BENCH_PACKS") else {
        return true;
    };
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .any(|enabled| enabled == pack || enabled == "all")
}

fn benchmark_baseline(c: &mut Criterion) {
    if bench_pack_enabled("uniform") {
        let uniform_pack = ScenarioPackKind::Uniform
            .load()
            .expect("uniform scenario pack should load");
        validate_pack(&uniform_pack, "uniform");
        benchmark_pathfinder(c, &uniform_pack.scenarios, Bfs);
        benchmark_pathfinder(c, &uniform_pack.scenarios, AStar);
        benchmark_pathfinder(c, &uniform_pack.scenarios, BidirectionalBfs);
        benchmark_pathfinder(c, &uniform_pack.scenarios, JumpPointSearch);
        benchmark_pathfinder(c, &uniform_pack.scenarios, RectangularSymmetryReduction);
    }

    if bench_pack_enabled("weighted") {
        let weighted_pack = ScenarioPackKind::Weighted
            .load()
            .expect("weighted scenario pack should load");
        validate_pack(&weighted_pack, "weighted");
        benchmark_pathfinder(c, &weighted_pack.scenarios, Dijkstra);
        benchmark_pathfinder(c, &weighted_pack.scenarios, AStar);
    }

    if bench_pack_enabled("atlas") {
        let atlas_pack = ScenarioPackKind::Atlas
            .load()
            .expect("atlas scenario pack should load");
        validate_pack(&atlas_pack, "uniform");
        benchmark_pathfinder(c, &atlas_pack.scenarios, Bfs);
        benchmark_pathfinder(c, &atlas_pack.scenarios, AStar);
        benchmark_hierarchical_pathfinder(c, &atlas_pack.scenarios);
    }

    if bench_pack_enabled("community") {
        let community_derived_pack = ScenarioPackKind::CommunityDerived
            .load()
            .expect("community-derived scenario pack should load");
        validate_pack(&community_derived_pack, "uniform");
        benchmark_pathfinder(c, &community_derived_pack.scenarios, Bfs);
        benchmark_pathfinder(c, &community_derived_pack.scenarios, AStar);
        benchmark_pathfinder(c, &community_derived_pack.scenarios, BidirectionalBfs);
        benchmark_pathfinder(c, &community_derived_pack.scenarios, JumpPointSearch);
        benchmark_pathfinder(
            c,
            &community_derived_pack.scenarios,
            RectangularSymmetryReduction,
        );
    }

    if bench_pack_enabled("story-grid") {
        let story_grid_lab_pack = ScenarioPackKind::StoryGridLab
            .load()
            .expect("story grid lab pack should load");
        validate_pack(&story_grid_lab_pack, "uniform");
        // Stress-nightly open-field-128 is opt-in (CONDOR_STORY_STRESS=1), same as CI tests.
        let include_story_stress =
            std::env::var("CONDOR_STORY_STRESS").ok().as_deref() == Some("1");
        let story_grid_for_bench: Vec<_> = story_grid_lab_pack
            .scenarios
            .iter()
            .filter(|scenario| include_story_stress || scenario.family != "story-open-field-stress")
            .collect();
        benchmark_pathfinder_refs(c, &story_grid_for_bench, Bfs);
        benchmark_pathfinder_refs(c, &story_grid_for_bench, AStar);
        benchmark_pathfinder_refs(c, &story_grid_for_bench, BidirectionalBfs);
        benchmark_pathfinder_refs(c, &story_grid_for_bench, JumpPointSearch);
        benchmark_pathfinder_refs(c, &story_grid_for_bench, RectangularSymmetryReduction);
    }

    if bench_pack_enabled("story-weighted") {
        let story_weighted_lab_pack = ScenarioPackKind::StoryWeightedLab
            .load()
            .expect("story weighted lab pack should load");
        validate_pack(&story_weighted_lab_pack, "weighted");
        benchmark_pathfinder(c, &story_weighted_lab_pack.scenarios, Dijkstra);
        benchmark_pathfinder(c, &story_weighted_lab_pack.scenarios, AStar);
    }

    if bench_pack_enabled("continuous") {
        let continuous_pack = load_polygon_scene_pack().expect("polygon scene pack should load");
        validate_polygon_pack(&continuous_pack);
        benchmark_polygon_pathfinder(c, &continuous_pack.scenes, VisibilityGraph);
        benchmark_polygon_pathfinder(c, &continuous_pack.scenes, TopologicalFractureSearch);
    }

    if bench_pack_enabled("continuous-stress") {
        let continuous_stress_pack =
            load_polygon_scene_stress_pack().expect("polygon stress pack should load");
        validate_polygon_pack(&continuous_stress_pack);
        benchmark_polygon_pathfinder(c, &continuous_stress_pack.scenes, VisibilityGraph);
        benchmark_polygon_pathfinder(c, &continuous_stress_pack.scenes, TopologicalFractureSearch);
    }

    if bench_pack_enabled("navmesh") {
        let navmesh_pack =
            load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");
        validate_navmesh_pack(&navmesh_pack);
        benchmark_navmesh_pathfinder(c, &navmesh_pack.scenarios, Polyanya);
        benchmark_navmesh_pathfinder(c, &navmesh_pack.scenarios, ChannelSearch);
        benchmark_navmesh_pathfinder(c, &navmesh_pack.scenarios, TAStar);
        benchmark_prepared_navmesh_pathfinder(c, &navmesh_pack.scenarios, TRAStarBuilder);
        benchmark_prepared_navmesh_pathfinder(
            c,
            &navmesh_pack.scenarios,
            TRAStarPortalTransitionCacheBuilder,
        );
        benchmark_prepared_navmesh_pathfinder(
            c,
            &navmesh_pack.scenarios,
            TRAStarWaypointDatabaseStaticBuilder,
        );
        benchmark_prepared_navmesh_pathfinder(
            c,
            &navmesh_pack.scenarios,
            TRAStarWaypointDatabaseLazyQueryBuilder,
        );
        benchmark_prepared_navmesh_pathfinder(
            c,
            &navmesh_pack.scenarios,
            TRAStarWaypointDatabaseAdaptiveLruBuilder,
        );
        benchmark_prepared_navmesh_pathfinder(
            c,
            &navmesh_pack.scenarios,
            TRAStarWaypointDatabaseTwoTierLruBuilder,
        );
        benchmark_prepared_navmesh_pathfinder(
            c,
            &navmesh_pack.scenarios,
            TRAStarWaypointDatabaseCostAwareEvictionBuilder,
        );
        benchmark_prepared_navmesh_pathfinder(
            c,
            &navmesh_pack.scenarios,
            TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder,
        );
        benchmark_prepared_navmesh_pathfinder(
            c,
            &navmesh_pack.scenarios,
            TRAStarWaypointDatabaseFixedDemotionRuleBuilder,
        );
        benchmark_prepared_navmesh_pathfinder(
            c,
            &navmesh_pack.scenarios,
            TRAStarWaypointDatabaseFixedPromotionRuleBuilder,
        );
        benchmark_prepared_navmesh_pathfinder(
            c,
            &navmesh_pack.scenarios,
            TRAStarWaypointDatabasePolicyProfileBuilder::default(),
        );
    }

    if bench_pack_enabled("any-angle") {
        let any_angle_pack =
            load_any_angle_benchmark_pack().expect("any-angle benchmark pack should load");
        validate_any_angle_pack(&any_angle_pack);
        benchmark_any_angle_pathfinder(c, &any_angle_pack.scenarios, ThetaStar);
        benchmark_any_angle_pathfinder(c, &any_angle_pack.scenarios, LazyThetaStar);
        benchmark_any_angle_pathfinder(c, &any_angle_pack.scenarios, Anya);
    }

    if bench_pack_enabled("any-angle-v1") {
        let any_angle_v1_pack =
            load_any_angle_benchmark_pack_v1().expect("any-angle v1 benchmark pack should load");
        validate_any_angle_pack(&any_angle_v1_pack);
        benchmark_any_angle_pathfinder(c, &any_angle_v1_pack.scenarios, Anya);
    }
}

fn benchmark_pathfinder<P: Pathfinder + Copy>(
    c: &mut Criterion,
    scenarios: &[benchmark_scenario_pack::BenchmarkScenario],
    pathfinder: P,
) {
    let refs: Vec<_> = scenarios.iter().collect();
    benchmark_pathfinder_refs(c, &refs, pathfinder);
}

fn benchmark_pathfinder_refs<P: Pathfinder + Copy>(
    c: &mut Criterion,
    scenarios: &[&benchmark_scenario_pack::BenchmarkScenario],
    pathfinder: P,
) {
    for scenario in scenarios {
        let benchmark_id = scenario.benchmark_id(pathfinder.name());
        c.bench_function(&benchmark_id, |bencher| {
            bencher.iter(|| {
                let result = pathfinder
                    .search(black_box(&scenario.grid), black_box(scenario.request))
                    .expect("benchmark grid request should be valid");
                black_box((result.cost(), result.stats().visited_nodes));
            });
        });
    }
}

fn benchmark_polygon_pathfinder<P: PolygonPathfinder + Copy>(
    c: &mut Criterion,
    scenes: &[PolygonSceneFixture],
    pathfinder: P,
) {
    for fixture in scenes {
        let benchmark_id = fixture.benchmark_id(pathfinder.name());
        c.bench_function(&benchmark_id, |bencher| {
            bencher.iter(|| {
                let result = pathfinder
                    .search(black_box(&fixture.scene), black_box(fixture.request))
                    .expect("benchmark polygon request should be valid");
                black_box((result.cost(), result.stats().visited_nodes));
            });
        });
    }
}

fn benchmark_navmesh_pathfinder<P: NavmeshPathfinder + Copy>(
    c: &mut Criterion,
    scenarios: &[NavmeshBenchmarkScenario],
    pathfinder: P,
) {
    for scenario in scenarios {
        let benchmark_id = scenario.benchmark_id(pathfinder.name());
        c.bench_function(&benchmark_id, |bencher| {
            bencher.iter(|| {
                let result = pathfinder
                    .search(black_box(&scenario.navmesh), black_box(scenario.query))
                    .expect("benchmark navmesh request should be valid");
                black_box((result.cost(), result.stats().visited_nodes));
            });
        });
    }
}

fn benchmark_prepared_navmesh_pathfinder<B>(
    c: &mut Criterion,
    scenarios: &[NavmeshBenchmarkScenario],
    builder: B,
) where
    B: PreparedNavmeshBuilder + Copy,
    B::Map: PreparedNavmeshSearch,
{
    for scenario in scenarios {
        let preprocess_id = format!("{}-preprocess/{}", builder.name(), scenario.benchmark_path);
        c.bench_function(&preprocess_id, |bencher| {
            bencher.iter(|| {
                let prepared = builder
                    .preprocess(black_box(&scenario.navmesh))
                    .expect("prepared navmesh preprocess should succeed on benchmark scenarios");
                black_box(prepared);
            });
        });

        let prepared = builder
            .preprocess(&scenario.navmesh)
            .expect("prepared navmesh preprocess should succeed on benchmark scenarios");
        let query_id = scenario.benchmark_id(builder.name());
        c.bench_function(&query_id, |bencher| {
            bencher.iter(|| {
                let result = prepared
                    .search(black_box(scenario.query))
                    .expect("prepared benchmark navmesh request should be valid");
                black_box((result.cost(), result.stats().visited_nodes));
            });
        });
    }
}

trait PreparedNavmeshSearch {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult;
}

impl PreparedNavmeshSearch for condor::PreparedTRAStar {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult {
        self.search(query)
    }
}

impl PreparedNavmeshSearch for condor::PreparedTRAStarPortalTransitionCache {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult {
        self.search(query)
    }
}

impl PreparedNavmeshSearch for condor::PreparedTRAStarWaypointDatabaseStatic {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult {
        self.search(query)
    }
}

impl PreparedNavmeshSearch for condor::PreparedTRAStarWaypointDatabaseLazyQuery {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult {
        self.search(query)
    }
}

impl PreparedNavmeshSearch for condor::PreparedTRAStarWaypointDatabaseAdaptiveLru {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult {
        self.search(query)
    }
}

impl PreparedNavmeshSearch for condor::PreparedTRAStarWaypointDatabaseTwoTierLru {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult {
        self.search(query)
    }
}

impl PreparedNavmeshSearch for condor::PreparedTRAStarWaypointDatabaseCostAwareEviction {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult {
        self.search(query)
    }
}

impl PreparedNavmeshSearch for condor::PreparedTRAStarWaypointDatabaseFixedAdmissionThreshold {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult {
        self.search(query)
    }
}

impl PreparedNavmeshSearch for condor::PreparedTRAStarWaypointDatabaseFixedDemotionRule {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult {
        self.search(query)
    }
}

impl PreparedNavmeshSearch for condor::PreparedTRAStarWaypointDatabaseFixedPromotionRule {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult {
        self.search(query)
    }
}

impl PreparedNavmeshSearch for condor::PreparedTRAStarWaypointDatabasePolicyProfile {
    fn search(&self, query: condor::NavmeshQuery) -> condor::NavmeshSearchResult {
        self.search(query)
    }
}

fn benchmark_any_angle_pathfinder<P: AnyAnglePathfinder + Copy>(
    c: &mut Criterion,
    scenarios: &[AnyAngleBenchmarkScenario],
    pathfinder: P,
) {
    for scenario in scenarios {
        let benchmark_id = scenario.benchmark_id(pathfinder.name());
        c.bench_function(&benchmark_id, |bencher| {
            bencher.iter(|| {
                let result = pathfinder
                    .search(black_box(&scenario.grid), black_box(scenario.request))
                    .expect("benchmark any-angle request should be valid");
                black_box((result.cost(), result.stats().visited_nodes));
            });
        });
    }
}

fn benchmark_hierarchical_pathfinder(
    c: &mut Criterion,
    scenarios: &[benchmark_scenario_pack::BenchmarkScenario],
) {
    let builder = HPAStarBuilder::new(10).expect("cluster size is positive");

    for scenario in scenarios {
        let preprocess_id = format!("hpa-star-preprocess/{}", scenario.benchmark_path);
        c.bench_function(&preprocess_id, |bencher| {
            bencher.iter(|| {
                let prepared = builder
                    .preprocess(black_box(&scenario.grid))
                    .expect("HPA* preprocess should succeed on atlas scenarios");
                black_box(prepared.name());
            });
        });

        let prepared = builder
            .preprocess(&scenario.grid)
            .expect("HPA* preprocess should succeed on atlas scenarios");
        let query_id = scenario.benchmark_id("hpa-star");
        c.bench_function(&query_id, |bencher| {
            bencher.iter(|| {
                let result = prepared
                    .search(black_box(scenario.request))
                    .expect("prepared benchmark grid request should be valid");
                black_box((result.cost(), result.stats().visited_nodes));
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

fn validate_polygon_pack(pack: &PolygonScenePack) {
    assert_eq!(
        pack.format_version, 1,
        "unexpected polygon scene-pack format version"
    );
    assert!(
        !pack.pack_id.trim().is_empty(),
        "polygon scene-pack id should not be empty"
    );

    for fixture in &pack.scenes {
        assert!(!fixture.scene_id.trim().is_empty());
        assert!(!fixture.family.trim().is_empty());
        assert!(!fixture.benchmark_reason().trim().is_empty());
    }
}

fn validate_navmesh_pack(pack: &NavmeshBenchmarkPack) {
    assert_eq!(
        pack.format_version, 1,
        "unexpected navmesh benchmark-pack format version"
    );
    assert!(
        !pack.pack_id.trim().is_empty(),
        "navmesh benchmark-pack id should not be empty"
    );

    for scenario in &pack.scenarios {
        assert!(!scenario.scenario_id.trim().is_empty());
        assert!(!scenario.family.trim().is_empty());
        assert!(!scenario.slice.trim().is_empty());
        assert!(!scenario.benchmark_reason.trim().is_empty());
    }
}

fn validate_any_angle_pack(pack: &AnyAngleBenchmarkPack) {
    assert_eq!(
        pack.format_version, 1,
        "unexpected any-angle benchmark-pack format version"
    );
    assert!(
        !pack.pack_id.trim().is_empty(),
        "any-angle benchmark-pack id should not be empty"
    );

    for scenario in &pack.scenarios {
        assert!(!scenario.scenario_id.trim().is_empty());
        assert!(!scenario.family.trim().is_empty());
        assert!(!scenario.slice.trim().is_empty());
        assert!(!scenario.benchmark_reason.trim().is_empty());
    }
}

criterion_group!(benches, benchmark_baseline);
criterion_main!(benches);
