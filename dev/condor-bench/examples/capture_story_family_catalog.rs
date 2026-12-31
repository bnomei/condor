//! Write story families, query policies and failure criteria to `story-family-catalog-v0.json`.

use std::{error::Error, fs};

use condor_bench::{output::catalog_output_path, story_family_catalog::StoryFamilyCatalog};

fn main() -> Result<(), Box<dyn Error>> {
    let json = serde_json::to_string_pretty(&StoryFamilyCatalog::export())?;
    let path = catalog_output_path("story-family-catalog-v0");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, json)?;
    println!("wrote story family catalog to {}", path.display());
    Ok(())
}
