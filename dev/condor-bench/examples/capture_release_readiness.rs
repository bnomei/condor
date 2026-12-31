//! Write the release checklist to `release-readiness-v0.json` without running
//! the validation commands listed in it.

use std::fs::File;

use condor_bench::{output::catalog_output_path, release_readiness::ReleaseReadiness};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = catalog_output_path("release-readiness-v0");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, ReleaseReadiness::gates())?;
    Ok(())
}
