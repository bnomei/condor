//! Write the benchmark progress catalog as JSON, sorted by row ID.
//! The first argument overrides the default `benchmark-progress-tracker-v0.json`.

use std::{env, error::Error, fs, path::PathBuf};

use condor_bench::benchmark_progress_tracker::BenchmarkProgressTracker;

fn main() -> Result<(), Box<dyn Error>> {
    let output_path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_output_path);

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(
        &output_path,
        serde_json::to_string_pretty(&BenchmarkProgressTracker::export())?,
    )?;
    println!(
        "wrote benchmark progress tracker to {}",
        output_path.display()
    );
    Ok(())
}

fn default_output_path() -> PathBuf {
    condor_bench::output::catalog_output_path("benchmark-progress-tracker-v0")
}
