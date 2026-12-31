//! Seed Anya and Theta* reports for the hand-authored any-angle pack.
//! Path costs come from solver runs; Criterion timings are synthetic.
//!
//! This clears `condor-seed-any-angle-lab-criterion` in the system temp directory
//! and overwrites both JSON reports and the Markdown seed note. Set
//! `CONDOR_EVIDENCE_OUTPUT_ROOT` to keep these files separate from measured runs.

use std::{env, error::Error, fs, path::Path};

use condor_bench::{
    any_angle_packs::load_any_angle_hand_authored_benchmark,
    capture_benchmark_report,
    output::{report_output_path, supporting_output_path},
};

fn main() -> Result<(), Box<dyn Error>> {
    let pack = load_any_angle_hand_authored_benchmark()?;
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

    let anya_out = report_output_path("anya-any-angle-hand-authored-benchmark");
    let theta_out = report_output_path("theta-star-any-angle-hand-authored-benchmark");
    let note_out = supporting_output_path("notes", "any-angle-lab-seed-note-v0.md");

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

    if let Some(parent) = note_out.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        &note_out,
        format!(
            "# Any-angle lab seed note\n\n\
Pack: `{}` ({} scenarios)\n\
Seed command: `cargo run --example seed_any_angle_reports`\n\
Manifest: `fixtures/any-angle/hand-authored-benchmark.toml`\n\n\
**Honesty:** timing slopes in the sibling JSON reports are synthetic placeholders.\n\
Path costs and scenario identity come from live Anya/Theta* solvers.\n\
Scorecard status remains **capture-only** until wall-clock\n\
`just bench-any-angle any-angle` + `capture_benchmark_report any-angle anya|theta-star`.\n\n\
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
