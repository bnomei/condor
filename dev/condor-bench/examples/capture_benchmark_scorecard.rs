//! Write the static benchmark and capture coverage rows to `benchmark-scorecard-v0.json`.
//! The scorecard does not check for local report files.

use std::{error::Error, fs};

use condor_bench::{benchmark_scorecard::BenchmarkScorecard, output::catalog_output_path};

fn main() -> Result<(), Box<dyn Error>> {
    let json = serde_json::to_string_pretty(BenchmarkScorecard::rows())?;
    let path = catalog_output_path("benchmark-scorecard-v0");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, json)?;
    println!("wrote benchmark scorecard to {}", path.display());
    Ok(())
}
