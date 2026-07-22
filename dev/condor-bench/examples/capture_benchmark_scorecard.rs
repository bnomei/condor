//! Emit the public benchmark/capture coverage scorecard as JSON.

use std::{error::Error, fs, path::Path};

use condor_bench::benchmark_scorecard::BenchmarkScorecard;

fn main() -> Result<(), Box<dyn Error>> {
    let json = serde_json::to_string_pretty(BenchmarkScorecard::rows())?;
    let path = Path::new("target/condor/catalogs/benchmark-scorecard-v0.json");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, json)?;
    println!("wrote benchmark scorecard to {}", path.display());
    Ok(())
}
