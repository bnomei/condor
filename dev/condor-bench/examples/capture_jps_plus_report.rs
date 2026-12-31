//! Compare JPS+ with online JPS and A* on the `story-grid-lab` maps selected
//! by `jps-plus-story.toml`. The JSON report separates the one-time JPS+ build
//! from each algorithm's total query time per map.
//!
//! ```sh
//! cargo run --example capture_jps_plus_report
//! ```

use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use condor_grid::{
    AStar, JpsPlusBuilder, JumpPointSearch, Pathfinder, PreparedGridSearch, PreprocessedGridBuilder,
};
use condor_harness::benchmark_scenario_pack::{BenchmarkScenario, load_story_grid_lab_pack};
use serde::{Deserialize, Serialize};

const MANIFEST: &str = include_str!("../fixtures/grid/jps-plus-story.toml");

#[derive(Debug, Deserialize)]
struct JpsPlusManifest {
    pack_id: String,
    map_groups: Vec<MapGroupSpec>,
}

#[derive(Debug, Deserialize)]
struct MapGroupSpec {
    map_id: String,
    family: String,
    role: String,
    min_queries: usize,
}

#[derive(Debug, Serialize)]
struct JpsPlusReport {
    format_version: u32,
    algorithm: String,
    pack_id: String,
    manifest_path: String,
    captured_at_epoch_seconds: u64,
    evidence_role: String,
    maps: Vec<MapReport>,
}

#[derive(Debug, Serialize)]
struct MapReport {
    map_id: String,
    family: String,
    role: String,
    width: usize,
    height: usize,
    query_count: usize,
    build_timing_ns: u128,
    cost_matches_astar: bool,
    cost_matches_online_jps: bool,
    jps_plus_total_query_ns: u128,
    online_jps_total_query_ns: u128,
    online_astar_total_query_ns: u128,
    jps_plus_total_visited: usize,
    online_jps_total_visited: usize,
    online_astar_total_visited: usize,
}

fn main() -> Result<(), Box<dyn Error>> {
    let out = default_path();
    capture_report(&out)?;
    println!("{}", out.display());
    Ok(())
}

/// Write per-map query totals and cost agreement flags. A missing map or too
/// few queries for a manifest group prevents the write.
pub fn capture_report(output_path: &Path) -> Result<(), Box<dyn Error>> {
    let manifest: JpsPlusManifest = toml::from_str(MANIFEST)?;
    let story = load_story_grid_lab_pack()?;
    let wanted: BTreeMap<_, _> = manifest
        .map_groups
        .iter()
        .map(|g| (g.map_id.as_str(), g))
        .collect();

    let mut by_map: BTreeMap<String, Vec<&BenchmarkScenario>> = BTreeMap::new();
    for s in &story.scenarios {
        let Some(map_id) = s.map_id.as_deref() else {
            continue;
        };
        if wanted.contains_key(map_id) {
            by_map.entry(map_id.to_string()).or_default().push(s);
        }
    }

    let builder = JpsPlusBuilder::new();
    let mut maps = Vec::new();

    for group in &manifest.map_groups {
        let scenarios = by_map
            .get(&group.map_id)
            .ok_or_else(|| format!("map_id {} missing from story-grid-lab pack", group.map_id))?;
        if scenarios.len() < group.min_queries {
            return Err(format!(
                "map {} has {} queries, need >= {}",
                group.map_id,
                scenarios.len(),
                group.min_queries
            )
            .into());
        }
        let sample = scenarios[0];
        let t = Instant::now();
        let prepared = builder.preprocess(&sample.grid)?;
        let build_timing_ns = t.elapsed().as_nanos();

        let mut cost_astar = true;
        let mut cost_jps = true;
        let mut plus_ns = 0u128;
        let mut jps_ns = 0u128;
        let mut astar_ns = 0u128;
        let mut plus_vis = 0usize;
        let mut jps_vis = 0usize;
        let mut astar_vis = 0usize;

        for s in scenarios {
            let t0 = Instant::now();
            let plus = prepared.search(s.request)?;
            plus_ns += t0.elapsed().as_nanos();
            plus_vis += plus.visited_nodes();

            let t0 = Instant::now();
            let jps = JumpPointSearch.search(&s.grid, s.request)?;
            jps_ns += t0.elapsed().as_nanos();
            jps_vis += jps.visited_nodes();

            let t0 = Instant::now();
            let astar = AStar.search(&s.grid, s.request)?;
            astar_ns += t0.elapsed().as_nanos();
            astar_vis += astar.visited_nodes();

            if plus.cost() != astar.cost() || plus.is_found() != astar.is_found() {
                cost_astar = false;
            }
            if plus.cost() != jps.cost() || plus.is_found() != jps.is_found() {
                cost_jps = false;
            }
        }

        maps.push(MapReport {
            map_id: group.map_id.clone(),
            family: group.family.clone(),
            role: group.role.clone(),
            width: sample.width,
            height: sample.height,
            query_count: scenarios.len(),
            build_timing_ns,
            cost_matches_astar: cost_astar,
            cost_matches_online_jps: cost_jps,
            jps_plus_total_query_ns: plus_ns,
            online_jps_total_query_ns: jps_ns,
            online_astar_total_query_ns: astar_ns,
            jps_plus_total_visited: plus_vis,
            online_jps_total_visited: jps_vis,
            online_astar_total_visited: astar_vis,
        });
    }

    let report = JpsPlusReport {
        format_version: 1,
        algorithm: "jps-plus".to_string(),
        pack_id: manifest.pack_id,
        manifest_path: "fixtures/grid/jps-plus-story.toml".to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        evidence_role: "jps-plus-discriminating-story-maps".to_string(),
        maps,
    };
    if let Some(p) = output_path.parent() {
        fs::create_dir_all(p)?;
    }
    fs::write(output_path, serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

fn default_path() -> PathBuf {
    condor_bench::output::report_output_path("jps-plus-story-v0")
}
