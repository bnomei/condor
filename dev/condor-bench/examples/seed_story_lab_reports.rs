//! Seed synthetic Criterion estimates and story-lab benchmark reports.
//!
//! Lands deterministic S1/S2 public artifacts without wall-clock `cargo bench`.
//! Re-run when story pack scenario ids change.
//!
//! Honesty: timing slopes are synthetic placeholders. Path costs and scenario
//! identity come from live solvers via the capture path.

use std::{env, error::Error, fs, path::Path};

use condor::benchmark_scenario_pack::{load_story_grid_lab_pack, load_story_weighted_lab_pack};

// The root example remains the temporary canonical home until T008 moves this
// capture path atomically with its remaining root consumers.
#[path = "../../../examples/capture_benchmark_report.rs"]
#[allow(dead_code)]
mod capture_benchmark_report;

fn main() -> Result<(), Box<dyn Error>> {
    let grid = load_story_grid_lab_pack()?;
    let weighted = load_story_weighted_lab_pack()?;
    let criterion_root = env::temp_dir().join("condor-seed-story-lab-criterion");
    if criterion_root.exists() {
        fs::remove_dir_all(&criterion_root)?;
    }
    fs::create_dir_all(&criterion_root)?;

    for (index, scenario) in grid.scenarios.iter().enumerate() {
        write_estimates(
            &criterion_root,
            &scenario.benchmark_id("astar"),
            80_000.0 + (index as f64 * 1_200.0),
        )?;
    }
    for (index, scenario) in weighted.scenarios.iter().enumerate() {
        write_estimates(
            &criterion_root,
            &scenario.benchmark_id("dijkstra"),
            95_000.0 + (index as f64 * 1_500.0),
        )?;
    }

    let out_dir = Path::new("artifacts/benchmark-reports");
    fs::create_dir_all(out_dir)?;
    let grid_out = out_dir.join("astar-story-grid-lab-pack-v0-alpha.json");
    let weighted_out = out_dir.join("dijkstra-story-weighted-lab-pack-v0-alpha.json");
    let note_out = out_dir.join("story-lab-seed-note-v0.md");

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::StoryGridLab,
        capture_benchmark_report::AlgorithmKind::AStar,
        &criterion_root,
        &grid_out,
    )?;
    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::StoryWeightedLab,
        capture_benchmark_report::AlgorithmKind::Dijkstra,
        &criterion_root,
        &weighted_out,
    )?;

    fs::write(
        &note_out,
        format!(
            "# Story lab seed note\n\n\
Packs:\n\
- `{}` ({})\n\
- `{}` ({})\n\n\
Seed command: `cargo run --example seed_story_lab_reports`\n\
Manifests: `fixtures/story_grid_lab_pack_v0.toml`, `fixtures/story_weighted_lab_pack_v0.toml`\n\n\
**Honesty:** timing slopes in the sibling JSON reports are synthetic placeholders for harness wiring.\n\
Path costs, visited nodes, and scenario identity come from live solvers and are suitable for correctness / expansion portfolio checks.\n\
Do **not** use seeded slopes for keep/revert latency claims until replaced by wall-clock\n\
`cargo bench --bench baseline` + `cargo run --example capture_benchmark_report -- story-grid-lab astar`\n\
(and story-weighted-lab dijkstra).\n\n\
Reports:\n\
- `{}`\n\
- `{}`\n",
            grid.pack_id,
            grid.scenarios.len(),
            weighted.pack_id,
            weighted.scenarios.len(),
            grid_out.display(),
            weighted_out.display()
        ),
    )?;

    println!("wrote {}", grid_out.display());
    println!("wrote {}", weighted_out.display());
    println!("wrote {}", note_out.display());
    let _ = fs::remove_dir_all(&criterion_root);
    Ok(())
}

fn write_estimates(root: &Path, benchmark_id: &str, slope: f64) -> Result<(), Box<dyn Error>> {
    let estimates_path = root
        .join(benchmark_id.replace('/', "_"))
        .join("new")
        .join("estimates.json");
    if let Some(parent) = estimates_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let payload = format!(
        r#"{{
  "mean": {{ "confidence_interval": {{ "confidence_level": 0.95, "lower_bound": {s}, "upper_bound": {s} }}, "point_estimate": {s}, "standard_error": 0.0 }},
  "median": {{ "confidence_interval": {{ "confidence_level": 0.95, "lower_bound": {s}, "upper_bound": {s} }}, "point_estimate": {s}, "standard_error": 0.0 }},
  "slope": {{ "confidence_interval": {{ "confidence_level": 0.95, "lower_bound": {s}, "upper_bound": {s} }}, "point_estimate": {s}, "standard_error": 0.0 }}
}}"#,
        s = slope
    );
    fs::write(&estimates_path, payload)?;
    fs::write(
        estimates_path.with_file_name("benchmark.json"),
        format!(r#"{{"full_id":"{benchmark_id}"}}"#),
    )?;
    Ok(())
}
