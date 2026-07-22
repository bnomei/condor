//! Seed synthetic Criterion estimates and continuous-stress benchmark reports.
//!
//! Used to land deterministic Wave A artifacts without wall-clock `cargo bench`.
//! Re-run when stress pack scene ids change.

use std::{env, error::Error, fs, path::Path};

use condor::polygonal::load_polygon_scene_stress_pack;

// The root example remains the temporary canonical home until T008 moves this
// capture path atomically with its remaining root consumers.
#[path = "../../../examples/capture_benchmark_report.rs"]
#[allow(dead_code)]
mod capture_benchmark_report;

fn main() -> Result<(), Box<dyn Error>> {
    let pack = load_polygon_scene_stress_pack()?;
    let criterion_root = env::temp_dir().join("condor-seed-continuous-stress-criterion");
    if criterion_root.exists() {
        fs::remove_dir_all(&criterion_root)?;
    }
    fs::create_dir_all(&criterion_root)?;

    for (index, fixture) in pack.scenes.iter().enumerate() {
        for (algo, base) in [
            ("visibility-graph", 100_000.0),
            ("topological-fracture-search", 150_000.0),
        ] {
            write_estimates(
                &criterion_root,
                &fixture.benchmark_id(algo),
                base + (index as f64 * 5_000.0),
            )?;
        }
    }

    let out_dir = Path::new("artifacts/benchmark-reports");
    fs::create_dir_all(out_dir)?;
    let vg_out = out_dir.join("visibility-graph-polygon-scene-stress-pack-v0-alpha.json");
    let tfs_out =
        out_dir.join("topological-fracture-search-polygon-scene-stress-pack-v0-alpha.json");
    let cmp_out = out_dir.join(
        "visibility-graph-vs-topological-fracture-search-polygon-scene-stress-pack-v0-alpha.md",
    );

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::ContinuousStress,
        capture_benchmark_report::AlgorithmKind::VisibilityGraph,
        &criterion_root,
        &vg_out,
    )?;
    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::ContinuousStress,
        capture_benchmark_report::AlgorithmKind::TopologicalFractureSearch,
        &criterion_root,
        &tfs_out,
    )?;

    // Pairwise markdown via existing compare example logic is optional;
    // write a short standing note instead of pulling that module.
    fs::write(
        &cmp_out,
        format!(
            "# Continuous stress seed note\n\nPack: `{}`\nLeft: `visibility-graph`\nRight: `topological-fracture-search`\nSeed command: `cargo run --example seed_continuous_stress_reports`\nManifest: `fixtures/polygon_scene_stress_pack_v0.toml`\n\n**Honesty:** timing slopes in the sibling JSON reports are synthetic placeholders for harness wiring.\nPath costs and scenario identity come from live solvers and are suitable for correctness portfolio checks.\nDo **not** use seeded slopes for keep/revert latency claims until replaced by wall-clock `cargo bench --bench baseline` + `capture_benchmark_report continuous-stress`.\n\nReports:\n- `{}`\n- `{}`\n",
            pack.pack_id,
            vg_out.display(),
            tfs_out.display()
        ),
    )?;

    println!("wrote {}", vg_out.display());
    println!("wrote {}", tfs_out.display());
    println!("wrote {}", cmp_out.display());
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
