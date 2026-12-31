//! Write the stability classifications for public surfaces to `stability-matrix-v0.json`.

use std::{error::Error, fs};

use condor_bench::{output::catalog_output_path, stability_matrix::StabilityMatrix};

fn main() -> Result<(), Box<dyn Error>> {
    let json = serde_json::to_string_pretty(StabilityMatrix::rows())?;
    let path = catalog_output_path("stability-matrix-v0");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, json)?;
    println!("wrote stability matrix to {}", path.display());
    Ok(())
}
