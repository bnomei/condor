use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::{Cell, Grid, Point, SearchRequest};

/// Maximum bytes accepted for a single header line (before the `map` keyword).
///
/// Header lines are short keywords (`type octile`, `height N`, ...); this caps
/// the in-flight allocation for untrusted header input.
const MAX_ATLAS_HEADER_LINE_BYTES: usize = 1 << 10;

/// Slack added to the width-relative map-row byte cap.
///
/// A valid row is one character per cell; the cap allows up to 4 bytes per
/// character (worst-case UTF-8) plus this slack for trailing whitespace or a
/// carriage return, so legitimate rows are never rejected.
const ATLAS_MAP_ROW_BYTE_SLACK: usize = 16;

/// Maximum bytes accepted for a single scenario line.
///
/// Scenario lines are a short map name plus eight numeric fields; this bounds
/// the per-line allocation while loading untrusted `.scen` files.
const MAX_ATLAS_SCENARIO_LINE_BYTES: usize = 1 << 13;

/// Reads one line from `reader` (up to, but excluding, the next `\n`), rejecting
/// lines longer than `max_bytes` before the whole line is buffered.
///
/// Atlas `.map`/`.scen` files are untrusted input, and [`BufRead::read_line`]
/// (and `BufRead::lines`) are unbounded: a single newline-free line can exhaust
/// memory regardless of the header dimension caps. This grows the buffer
/// incrementally and errors as soon as the cap is exceeded. A trailing `\r` is
/// stripped to match `BufRead::lines` for CRLF input. Returns `Ok(None)` at EOF
/// when no bytes were buffered.
fn read_capped_line<R: BufRead>(
    reader: &mut R,
    max_bytes: usize,
) -> Result<Option<String>, Box<dyn Error>> {
    let mut buf: Vec<u8> = Vec::new();

    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            break;
        }

        if let Some(newline) = available.iter().position(|&byte| byte == b'\n') {
            if buf.len() + newline > max_bytes {
                return Err(line_too_long_error(max_bytes));
            }
            buf.extend_from_slice(&available[..newline]);
            reader.consume(newline + 1);
            return Ok(Some(finish_capped_line(buf)?));
        }

        let len = available.len();
        if buf.len() + len > max_bytes {
            return Err(line_too_long_error(max_bytes));
        }
        buf.extend_from_slice(available);
        reader.consume(len);
    }

    if buf.is_empty() {
        Ok(None)
    } else {
        Ok(Some(finish_capped_line(buf)?))
    }
}

fn finish_capped_line(mut buf: Vec<u8>) -> Result<String, Box<dyn Error>> {
    if buf.last() == Some(&b'\r') {
        buf.pop();
    }
    Ok(String::from_utf8(buf)?)
}

fn line_too_long_error(max_bytes: usize) -> Box<dyn Error> {
    format!("atlas line exceeds the maximum of {max_bytes} bytes").into()
}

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
        let mut reader = BufReader::new(file);

        let mut width = 0;
        let mut height = 0;

        // Header
        while let Some(line) = read_capped_line(&mut reader, MAX_ATLAS_HEADER_LINE_BYTES)? {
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
        // A valid row is `width` characters; cap the per-row read relative to
        // the declared width so an over-long row is rejected before it is fully
        // buffered, instead of allocating an unbounded String and Vec<char>.
        let max_row_bytes = width
            .saturating_mul(4)
            .saturating_add(ATLAS_MAP_ROW_BYTE_SLACK);
        for y in 0..height {
            let line =
                read_capped_line(&mut reader, max_row_bytes)?.ok_or("unexpected end of map file")?;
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
        let mut reader = BufReader::new(file);

        // Skip header
        read_capped_line(&mut reader, MAX_ATLAS_SCENARIO_LINE_BYTES)?.ok_or("empty scenario file")?;

        for _ in 0..line_index {
            read_capped_line(&mut reader, MAX_ATLAS_SCENARIO_LINE_BYTES)?
                .ok_or("scenario line index out of bounds")?;
        }

        let line = read_capped_line(&mut reader, MAX_ATLAS_SCENARIO_LINE_BYTES)?
            .ok_or("scenario line index out of bounds")?;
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
    fn load_rejects_overlong_map_row_before_buffering_it() {
        // A small valid header (width 2) followed by a row far longer than the
        // declared width must be rejected by the per-row byte cap rather than
        // allocating the whole line into a String and Vec<char>.
        let mut contents = String::from("type octile\nheight 1\nwidth 2\nmap\n");
        contents.push_str(&".".repeat(100_000));
        contents.push('\n');
        let path = write_temp_map("overlong-row", &contents);

        let error = AtlasMap::load(&path).expect_err("overlong map row should be rejected");
        assert!(
            error.to_string().contains("exceeds the maximum"),
            "unexpected error: {error}"
        );

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn load_rejects_overlong_header_line() {
        // Header lines are capped too, so a single giant pre-`map` line cannot
        // exhaust memory before dimensions are even known.
        let mut contents = String::from("type ");
        contents.push_str(&"x".repeat(5_000));
        contents.push('\n');
        let path = write_temp_map("overlong-header", &contents);

        let error = AtlasMap::load(&path).expect_err("overlong header line should be rejected");
        assert!(
            error.to_string().contains("exceeds the maximum"),
            "unexpected error: {error}"
        );

        let _ = std::fs::remove_file(&path);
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
