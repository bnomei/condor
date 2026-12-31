//! Seed two reports: A* on `story-grid-lab` and Dijkstra on `story-weighted-lab`.
//! Path costs and visited-node counts come from solver runs; Criterion timings
//! are synthetic.
//!
//! This clears `condor-seed-story-lab-criterion` in the system temp directory
//! and overwrites both JSON reports and the Markdown seed note. Set
//! `CONDOR_EVIDENCE_OUTPUT_ROOT` to keep these files separate from measured runs.

use std::{env, error::Error, fs, path::Path};

use condor_bench::{
    capture_benchmark_report,
    output::{report_output_path, supporting_output_path},
};
use condor_harness::benchmark_scenario_pack::{
    load_story_grid_lab_pack, load_story_weighted_lab_pack,
};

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

    let grid_out = report_output_path("astar-story-grid-lab-pack-v0-alpha");
    let weighted_out = report_output_path("dijkstra-story-weighted-lab-pack-v0-alpha");
    let note_out = supporting_output_path("notes", "story-lab-seed-note-v0.md");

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

    if let Some(parent) = note_out.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        &note_out,
        format!(
            "# Story lab seed note\n\n\
Packs:\n\
- `{}` ({})\n\
- `{}` ({})\n\n\
Seed command: `cargo run --example seed_story_reports`\n\
Manifests: `fixtures/grid/story/grid-lab.toml`, `fixtures/grid/story/weighted-lab.toml`\n\n\
**Honesty:** timing slopes in the sibling JSON reports are synthetic placeholders for harness wiring.\n\
Path costs, visited nodes, and scenario identity come from live solvers and are suitable for correctness / expansion portfolio checks.\n\
Do **not** use seeded slopes for keep/revert latency claims until replaced by wall-clock\n\
`CONDOR_STORY_STRESS=1 just bench-grid-lab story-grid,story-weighted` followed by\n\
`cargo run -p condor-bench --example capture_benchmark_report -- story-grid-lab astar`\n\
(repeat with `story-weighted-lab dijkstra`).\n\n\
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
