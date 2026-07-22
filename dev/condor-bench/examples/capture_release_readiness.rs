//! Emit the pre-release readiness summary over landed readiness packets as JSON.

use std::fs::File;
use std::path::Path;

use condor_bench::release_readiness::ReleaseReadiness;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new("target/condor/catalogs/release-readiness-v0.json");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, ReleaseReadiness::gates())?;
    Ok(())
}
