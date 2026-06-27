use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::{Cell, Grid, Point, SearchRequest};

#[derive(Debug)]
pub struct AtlasMap {
    pub width: usize,
    pub height: usize,
    pub grid: Grid,
}

impl AtlasMap {
    /// Maximum width or height accepted from a map header.
    ///
    /// Map files are untrusted input; a header may declare large but
    /// non-overflowing dimensions to drive memory exhaustion. Headers above
    /// this bound are rejected before any allocation.
    pub const MAX_MAP_DIMENSION: usize = 1 << 16;

    /// Maximum total cell count (`width * height`) accepted from a header.
    ///
    /// Bounds the grid allocation (~9 bytes/cell) regardless of the declared
    /// aspect ratio. Comfortably covers standard Moving AI benchmark maps.
    pub const MAX_MAP_CELLS: usize = 1 << 24;

    pub fn load(path: impl AsRef<Path>) -> Result<Self, Box<dyn Error>> {
        let file = File::open(resolve_repo_path(path))?;
        let reader = BufReader::new(file);
        let mut lines = reader.lines();

        let mut width = 0;
        let mut height = 0;

        // Header
        for line in lines.by_ref() {
            let line = line?;
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }

            match parts[0] {
                "type" => {
                    if parts.len() < 2 || parts[1] != "octile" {
                        // We still accept it but Moving AI is usually octile
                    }
                }
                "height" => {
                    let value = parts.get(1).ok_or("map height header is missing a value")?;
                    height = value.parse()?;
                }
                "width" => {
                    let value = parts.get(1).ok_or("map width header is missing a value")?;
                    width = value.parse()?;
                }
                "map" => break,
                _ => {}
            }
        }

        if width == 0 || height == 0 {
            return Err("invalid map dimensions".into());
        }
        if width > Self::MAX_MAP_DIMENSION || height > Self::MAX_MAP_DIMENSION {
            return Err(format!(
                "map dimensions {width}x{height} exceed the maximum of {}",
                Self::MAX_MAP_DIMENSION
            )
            .into());
        }
        let cell_count = width
            .checked_mul(height)
            .ok_or("map cell count overflows usize")?;
        if cell_count > Self::MAX_MAP_CELLS {
            return Err(format!(
                "map cell count {cell_count} exceeds the maximum of {}",
                Self::MAX_MAP_CELLS
            )
            .into());
        }

        let mut grid = Grid::new(width, height)?;
        for y in 0..height {
            let line = lines.next().ok_or("unexpected end of map file")??;
            let chars: Vec<char> = line.chars().collect();
            if chars.len() < width {
                return Err(format!("map line {y} is too short").into());
            }

            for (x, &c) in chars.iter().enumerate().take(width) {
                match c {
                    '.' | 'G' | 'S' => {
                        // Passable
                    }
                    '@' | 'O' | 'T' | 'W' => {
                        grid.set_cell(Point::new(x, y), Cell::Blocked);
                    }
                    _ => {
                        // Treat unknown as blocked for safety, or passable?
                        // Moving AI: . G S are passable.
                        grid.set_cell(Point::new(x, y), Cell::Blocked);
                    }
                }
            }
        }

        Ok(Self {
            width,
            height,
            grid,
        })
    }
}

#[derive(Debug)]
pub struct AtlasScenario {
    pub start: Point,
    pub goal: Point,
    pub optimal_length: f64,
}

impl AtlasScenario {
    pub fn load_line(path: impl AsRef<Path>, line_index: usize) -> Result<Self, Box<dyn Error>> {
        let file = File::open(resolve_repo_path(path))?;
        let reader = BufReader::new(file);
        let mut lines = reader.lines();

        // Skip header
        lines.next().ok_or("empty scenario file")??;

        for _ in 0..line_index {
            lines.next().ok_or("scenario line index out of bounds")??;
        }

        let line = lines.next().ok_or("scenario line index out of bounds")??;
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 9 {
            return Err("invalid scenario line format".into());
        }

        let startx: usize = parts[4].parse()?;
        let starty: usize = parts[5].parse()?;
        let goalx: usize = parts[6].parse()?;
        let goaly: usize = parts[7].parse()?;
        let optimal_length: f64 = parts[8].parse()?;

        Ok(Self {
            start: Point::new(startx, starty),
            goal: Point::new(goalx, goaly),
            optimal_length,
        })
    }
}

pub fn load_atlas_request(
    map_path: impl AsRef<Path>,
    scen_path: impl AsRef<Path>,
    line_index: usize,
) -> Result<(Grid, SearchRequest, f64), Box<dyn Error>> {
    let map = AtlasMap::load(map_path)?;
    let scen = AtlasScenario::load_line(scen_path, line_index)?;

    let request = SearchRequest::new(scen.start, scen.goal);
    Ok((map.grid, request, scen.optimal_length))
}

fn resolve_repo_path(path: impl AsRef<Path>) -> std::path::PathBuf {
    let path = path.as_ref();
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
    }
}

#[cfg(test)]
mod tests {
    use super::AtlasMap;
    use std::io::Write;

    fn write_temp_map(name: &str, contents: &str) -> std::path::PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!("condor-atlas-{name}.map"));
        let mut file = std::fs::File::create(&path).expect("temp map file should be creatable");
        file.write_all(contents.as_bytes())
            .expect("temp map file should be writable");
        path
    }

    #[test]
    fn load_rejects_oversized_dimensions_without_allocating() {
        // Header declares feasible-but-huge dimensions (product fits in usize).
        // Must fail fast with a structured error rather than allocating
        // billions of cells or panicking via `.expect`.
        let path = write_temp_map(
            "oversized",
            "type octile\nheight 100000\nwidth 100000\nmap\n",
        );

        let error = AtlasMap::load(&path).expect_err("oversized header should be rejected");
        assert!(
            error.to_string().contains("exceed"),
            "unexpected error: {error}"
        );

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn load_returns_error_on_value_less_dimension_header() {
        // A bare `height` token (no value) must surface a structured error,
        // not panic on parts[1].
        for (name, header) in [
            ("missing-height", "type octile\nheight\nwidth 2\nmap\n"),
            ("missing-width", "type octile\nheight 2\nwidth\nmap\n"),
        ] {
            let path = write_temp_map(name, header);
            let error = AtlasMap::load(&path)
                .expect_err("value-less dimension header should be rejected");
            assert!(
                error.to_string().contains("missing a value"),
                "unexpected error: {error}"
            );
            let _ = std::fs::remove_file(&path);
        }
    }

    #[test]
    fn load_accepts_small_trusted_map() {
        let path = write_temp_map("small", "type octile\nheight 2\nwidth 2\nmap\n..\n.@\n");

        let map = AtlasMap::load(&path).expect("small map should load");
        assert_eq!(map.width, 2);
        assert_eq!(map.height, 2);

        let _ = std::fs::remove_file(&path);
    }
}
