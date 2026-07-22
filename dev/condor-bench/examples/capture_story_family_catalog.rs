//! Emit the pathfinding story-family catalog (corpus wave S0) as JSON.

use std::{error::Error, fs, path::Path};

use condor_bench::story_family_catalog::StoryFamilyCatalog;

fn main() -> Result<(), Box<dyn Error>> {
    let json = serde_json::to_string_pretty(&StoryFamilyCatalog::export())?;
    let path = Path::new("target/condor/catalogs/story-family-catalog-v0.json");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, json)?;
    println!("wrote story family catalog to {}", path.display());
    Ok(())
}
