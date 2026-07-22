//! Emit the external stability classification matrix as JSON.

use std::{error::Error, fs, path::Path};

use condor_bench::stability_matrix::StabilityMatrix;

fn main() -> Result<(), Box<dyn Error>> {
    let json = serde_json::to_string_pretty(StabilityMatrix::rows())?;
    let path = Path::new("target/condor/catalogs/stability-matrix-v0.json");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, json)?;
    println!("wrote stability matrix to {}", path.display());
    Ok(())
}
