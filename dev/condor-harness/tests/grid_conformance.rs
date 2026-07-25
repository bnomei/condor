//! Grid **conformance** corpus: uniform/weighted cases, atlas keys, community-derived packs.
//!
//! Correctness and scenario-pack materialization for discrete grid search (including
//! preprocessed HPA* and weighted packs). Loads harness-owned fixtures only; does not
//! write capture reports or resolve Criterion estimates under `target/condor/`.

use condor_grid::Point;
use condor_harness::{
    atlas::{AtlasMap, load_atlas_request},
    benchmark_scenario_pack::ScenarioPackKind,
};

#[path = "grid_conformance/community_cases.rs"]
mod community_cases;
#[path = "grid_conformance/correctness_cases.rs"]
mod correctness_cases;
#[path = "grid_conformance/preprocessed_grid_hpastar.rs"]
mod preprocessed_grid_hpastar;
#[path = "grid_conformance/support.rs"]
mod support;
#[path = "grid_conformance/uniform_cases.rs"]
mod uniform_cases;
#[path = "grid_conformance/weighted_cases.rs"]
mod weighted_cases;
#[path = "grid_conformance/weighted_scenarios.rs"]
mod weighted_scenarios;

#[test]
fn atlas_resolves_only_the_four_frozen_logical_assets() {
    let map = AtlasMap::load("fixtures/atlas/tiny.map").expect("known atlas map");
    assert_eq!((map.width, map.height), (4, 4));

    let (_, request, _) =
        load_atlas_request("fixtures/atlas/tiny.map", "fixtures/atlas/tiny.map.scen", 0)
            .expect("known atlas pair");
    assert_eq!(request.start, Point::new(0, 0));

    let error = AtlasMap::load("/tmp/untrusted.map").expect_err("arbitrary paths are rejected");
    assert!(error.to_string().contains("logical_key"));
}

#[test]
fn atlas_pack_preserves_serialized_provenance_keys() {
    let pack = ScenarioPackKind::Atlas.load().expect("atlas pack");
    let provenance = pack.scenarios[0]
        .provenance
        .as_ref()
        .expect("atlas provenance");
    assert_eq!(provenance.source_map, "fixtures/atlas/tiny.map");
    assert_eq!(provenance.source_scen, "fixtures/atlas/tiny.map.scen");
}
