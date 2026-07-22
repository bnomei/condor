//! Emit the curated benchmark progress tracker catalog as JSON.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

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
    Path::new("target").join("condor")
        .join("catalogs")
        .join("benchmark-progress-tracker-v0.json")
}
