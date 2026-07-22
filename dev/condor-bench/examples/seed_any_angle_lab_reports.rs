//! Seed synthetic Criterion estimates for the full any-angle pack (smoke + S2 lab).
//!
//! Replaces lagging toy-only (2-scenario) artifacts with full-pack reports so
//! public surfaces do not claim Covered timings for a subset of the fixture.
//!
//! Honesty: timing slopes are synthetic. Path costs come from live solvers.

use std::{env, error::Error, fs, path::Path};

use condor::any_angle::load_any_angle_benchmark_pack;

// The root example remains the temporary canonical home until T008 moves this
// capture path atomically with its remaining root consumers.
#[path = "../../../examples/capture_benchmark_report.rs"]
#[allow(dead_code)]
mod capture_benchmark_report;

fn main() -> Result<(), Box<dyn Error>> {
    let pack = load_any_angle_benchmark_pack()?;
    let criterion_root = env::temp_dir().join("condor-seed-any-angle-lab-criterion");
    if criterion_root.exists() {
        fs::remove_dir_all(&criterion_root)?;
    }
    fs::create_dir_all(&criterion_root)?;

    for (index, scenario) in pack.scenarios.iter().enumerate() {
        for (algo, base) in [("anya", 70_000.0), ("theta-star", 75_000.0)] {
            write_estimates(
                &criterion_root,
                &scenario.benchmark_id(algo),
                base + (index as f64 * 900.0),
            )?;
        }
    }

    let out_dir = Path::new("artifacts/benchmark-reports");
    fs::create_dir_all(out_dir)?;
    let anya_out = out_dir.join("anya-any-angle-benchmark-pack-v0-alpha.json");
    let theta_out = out_dir.join("theta-star-any-angle-benchmark-pack-v0-alpha.json");
    let note_out = out_dir.join("any-angle-lab-seed-note-v0.md");

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::AnyAngle,
        capture_benchmark_report::AlgorithmKind::Anya,
        &criterion_root,
        &anya_out,
    )?;
    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::AnyAngle,
        capture_benchmark_report::AlgorithmKind::ThetaStar,
        &criterion_root,
        &theta_out,
    )?;

    fs::write(
        &note_out,
        format!(
            "# Any-angle lab seed note\n\n\
Pack: `{}` ({} scenarios)\n\
Seed command: `cargo run --example seed_any_angle_lab_reports`\n\
Manifest: `fixtures/any_angle_benchmark_pack_v0.toml`\n\n\
**Honesty:** timing slopes in the sibling JSON reports are synthetic placeholders.\n\
Path costs and scenario identity come from live Anya/Theta* solvers.\n\
Scorecard status remains **capture-only** until wall-clock\n\
`cargo bench --bench baseline` + `capture_benchmark_report any-angle anya|theta-star`.\n\n\
Reports:\n\
- `{}`\n\
- `{}`\n",
            pack.pack_id,
            pack.scenarios.len(),
            anya_out.display(),
            theta_out.display()
        ),
    )?;

    println!(
        "wrote {} ({} scenarios)",
        anya_out.display(),
        pack.scenarios.len()
    );
    println!("wrote {}", theta_out.display());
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
