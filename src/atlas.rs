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
                    height = parts[1].parse()?;
                }
                "width" => {
                    width = parts[1].parse()?;
                }
                "map" => break,
                _ => {}
            }
        }

        if width == 0 || height == 0 {
            return Err("invalid map dimensions".into());
        }

        let mut grid = Grid::new(width, height).expect("grid dimensions are valid");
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
