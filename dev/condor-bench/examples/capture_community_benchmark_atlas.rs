//! Export community benchmark families and their derived scenarios as JSON.
//! An optional output path overrides `community-benchmark-atlas-v0.json`.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use condor_bench::community_benchmark_atlas::{
    COMMUNITY_BENCHMARK_DERIVED_MANIFEST_PATH, CommunityBenchmarkAtlas,
};
use serde::Serialize;

#[derive(Debug, Serialize)]
struct CommunityBenchmarkAtlasFamilyRow {
    family_id: &'static str,
    display_name: &'static str,
    source_name: &'static str,
    source_url: &'static str,
    citation: &'static str,
    derivation_mode: &'static str,
    supported_problem_models: Vec<&'static str>,
    manifest_path: &'static str,
    local_fixture_status: &'static str,
    inspiration_note: &'static str,
    rationale: &'static str,
}

#[derive(Debug, Serialize)]
struct CommunityBenchmarkAtlasScenarioRow {
    family_id: &'static str,
    scenario_id: String,
    benchmark_path: String,
    manifest_path: &'static str,
    local_availability: bool,
    width: usize,
    height: usize,
    movement_model: String,
    cost_model: String,
    benchmark_reason: String,
    start: [usize; 2],
    goal: [usize; 2],
    source_name: &'static str,
    source_url: &'static str,
    citation: &'static str,
    derivation_mode: &'static str,
    inspiration_note: &'static str,
}

#[derive(Debug, Serialize)]
struct CommunityBenchmarkAtlasExport {
    packet_id: &'static str,
    manifest_path: &'static str,
    families: Vec<CommunityBenchmarkAtlasFamilyRow>,
    scenarios: Vec<CommunityBenchmarkAtlasScenarioRow>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let output_path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_output_path);
    capture_atlas(&output_path)?;
    println!("{}", output_path.display());
    Ok(())
}

/// Include source citations and derivation details for each scenario. An
/// unknown family ID in the scenario pack stops the export before writing.
pub fn capture_atlas(output_path: &Path) -> Result<(), Box<dyn Error>> {
    let families = CommunityBenchmarkAtlas::families()
        .iter()
        .copied()
        .map(|family| CommunityBenchmarkAtlasFamilyRow {
            family_id: family.family_id(),
            display_name: family.display_name(),
            source_name: family.source_name(),
            source_url: family.source_url(),
            citation: family.citation(),
            derivation_mode: family.derivation_mode().slug(),
            supported_problem_models: family.supported_problem_models().to_vec(),
            manifest_path: family.manifest_path(),
            local_fixture_status: family.local_fixture_status(),
            inspiration_note: family.inspiration_note(),
            rationale: family.rationale(),
        })
        .collect::<Vec<_>>();

    let scenarios = CommunityBenchmarkAtlas::scenario_index()?
        .into_iter()
        .map(|row| CommunityBenchmarkAtlasScenarioRow {
            family_id: row.family_id(),
            scenario_id: row.scenario_id().to_owned(),
            benchmark_path: row.benchmark_path().to_owned(),
            manifest_path: row.manifest_path(),
            local_availability: row.local_availability(),
            width: row.width(),
            height: row.height(),
            movement_model: row.movement_model().to_owned(),
            cost_model: row.cost_model().to_owned(),
            benchmark_reason: row.benchmark_reason().to_owned(),
            start: row.start(),
            goal: row.goal(),
            source_name: row.source_name(),
            source_url: row.source_url(),
            citation: row.citation(),
            derivation_mode: row.derivation_mode().slug(),
            inspiration_note: row.inspiration_note(),
        })
        .collect::<Vec<_>>();

    let export = CommunityBenchmarkAtlasExport {
        packet_id: "community-benchmark-atlas-v0",
        manifest_path: COMMUNITY_BENCHMARK_DERIVED_MANIFEST_PATH,
        families,
        scenarios,
    };

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(output_path, serde_json::to_string_pretty(&export)?)?;
    Ok(())
}

fn default_output_path() -> PathBuf {
    condor_bench::output::catalog_output_path("community-benchmark-atlas-v0")
}
