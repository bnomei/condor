//! Moving AI Benchmarks (`.map` / `.scen`) loader for the benchmark harness.
//!
//! Closed embedded atlas used when scenario packs select the `atlas` generator
//! or when tools need a single map/scenario pair via [`load_atlas_request`].
//! The loader accepts only the four logical Moving AI keys retained in the
//! scenario manifests; it never interprets filesystem paths. This is **not** the community-derived atlas
//! ([`condor_bench::community_benchmark_atlas`]), which only cites upstream suites.
//!
//! # Untrusted input bounds
//!
//! | Surface | Limit |
//! |---------|-------|
//! | Map width/height | [`AtlasMap::MAX_MAP_DIMENSION`] (65536) |
//! | Map cells | [`AtlasMap::MAX_MAP_CELLS`] (16_777_216) |
//! | Header line | 1024 bytes |
//! | Map row | `width * 4 + 16` bytes |
//! | Scenario line | 8192 bytes |
//!
//! Oversized dimensions or overlong lines fail before buffering the full row.

use std::io::{BufRead, Cursor};

use crate::{CorpusError as ArtifactDataError, CorpusError as ArtifactLoadError};
use condor_grid::{Cell, Grid, Point, SearchRequest};

const MAX_ATLAS_HEADER_LINE_BYTES: usize = 1 << 10;

const ATLAS_MAP_ROW_BYTE_SLACK: usize = 16;

const MAX_ATLAS_SCENARIO_LINE_BYTES: usize = 1 << 13;

const TINY_MAP: &[u8] = include_bytes!("../fixtures/grid/moving-ai-atlas/tiny.map");
const TINY_SCEN: &[u8] = include_bytes!("../fixtures/grid/moving-ai-atlas/tiny.map.scen");
const LARGE_MAP: &[u8] = include_bytes!("../fixtures/grid/moving-ai-atlas/large.map");
const LARGE_SCEN: &[u8] = include_bytes!("../fixtures/grid/moving-ai-atlas/large.map.scen");

fn atlas_asset(key: &str) -> Result<&'static [u8], ArtifactDataError> {
    match key {
        "fixtures/atlas/tiny.map" => Ok(TINY_MAP),
        "fixtures/atlas/tiny.map.scen" => Ok(TINY_SCEN),
        "fixtures/atlas/large.map" => Ok(LARGE_MAP),
        "fixtures/atlas/large.map.scen" => Ok(LARGE_SCEN),
        _ => Err(ArtifactDataError::invalid_value(
            "Moving AI atlas",
            "logical_key",
            crate::ArtifactContractLocation::NONE,
            key,
        )),
    }
}

fn read_capped_line<R: BufRead>(
    reader: &mut R,
    max_bytes: usize,
) -> Result<Option<String>, ArtifactDataError> {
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

fn finish_capped_line(mut buf: Vec<u8>) -> Result<String, ArtifactDataError> {
    if buf.last() == Some(&b'\r') {
        buf.pop();
    }
    Ok(String::from_utf8(buf)?)
}

fn line_too_long_error(max_bytes: usize) -> ArtifactDataError {
    ArtifactDataError::out_of_bounds(
        "Moving AI atlas",
        "line_bytes",
        crate::ArtifactContractLocation::NONE,
        max_bytes,
    )
}

/// Parsed Moving AI `.map` grid with enforced dimension and line-size caps.
///
/// Tile contract: `.`, `G`, and `S` are passable; `@`, `O`, `T`, `W`, and any
/// unknown character are blocked.
#[derive(Debug)]
pub struct AtlasMap {
    pub width: usize,
    pub height: usize,
    pub grid: Grid,
}

impl AtlasMap {
    /// Maximum allowed width or height before grid allocation.
    pub const MAX_MAP_DIMENSION: usize = 1 << 16;

    /// Maximum allowed `width * height` before grid allocation.
    pub const MAX_MAP_CELLS: usize = 1 << 24;

    /// Loads one approved logical `.map` asset, rejecting unknown keys.
    ///
    /// # Errors
    ///
    /// Returns [`ArtifactLoadError`] for I/O, decoding, header, dimension, or
    /// grid materialization failures.
    pub fn load(logical_key: &str) -> Result<Self, ArtifactLoadError> {
        atlas_asset(logical_key)
            .and_then(|bytes| Self::load_reader(Cursor::new(bytes)))
            .map_err(ArtifactLoadError::atlas)
    }

    fn load_reader<R: BufRead>(mut reader: R) -> Result<Self, ArtifactDataError> {
        let mut width = 0;
        let mut height = 0;

        while let Some(line) = read_capped_line(&mut reader, MAX_ATLAS_HEADER_LINE_BYTES)? {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }

            match parts[0] {
                "height" => {
                    let value = parts.get(1).ok_or_else(|| {
                        ArtifactDataError::missing_required_field("Moving AI map", "height")
                    })?;
                    height = value.parse()?;
                }
                "width" => {
                    let value = parts.get(1).ok_or_else(|| {
                        ArtifactDataError::missing_required_field("Moving AI map", "width")
                    })?;
                    width = value.parse()?;
                }
                "map" => break,
                // Includes `type` (usually octile); other keys are ignored.
                _ => {}
            }
        }

        if width == 0 || height == 0 {
            return Err(ArtifactDataError::out_of_bounds(
                "Moving AI map",
                "dimensions",
                crate::ArtifactContractLocation::NONE,
                format!("{width}x{height}"),
            ));
        }
        if width > Self::MAX_MAP_DIMENSION || height > Self::MAX_MAP_DIMENSION {
            return Err(ArtifactDataError::out_of_bounds(
                "Moving AI map",
                "dimensions",
                crate::ArtifactContractLocation::NONE,
                format!("{width}x{height}"),
            ));
        }
        let cell_count = width.checked_mul(height).ok_or_else(|| {
            ArtifactDataError::out_of_bounds(
                "Moving AI map",
                "cell_count",
                crate::ArtifactContractLocation::NONE,
                format!("{width}x{height}"),
            )
        })?;
        if cell_count > Self::MAX_MAP_CELLS {
            return Err(ArtifactDataError::out_of_bounds(
                "Moving AI map",
                "cell_count",
                crate::ArtifactContractLocation::NONE,
                cell_count,
            ));
        }

        let mut grid = Grid::new(width, height)?;
        let max_row_bytes = width
            .saturating_mul(4)
            .saturating_add(ATLAS_MAP_ROW_BYTE_SLACK);
        for y in 0..height {
            let line = read_capped_line(&mut reader, max_row_bytes)?.ok_or_else(|| {
                ArtifactDataError::missing_required_field("Moving AI map", "rows")
            })?;
            let chars: Vec<char> = line.chars().collect();
            if chars.len() < width {
                return Err(ArtifactDataError::inconsistent_data(
                    "Moving AI map",
                    "row_width",
                    crate::ArtifactContractLocation::row(y),
                    chars.len(),
                ));
            }

            for (x, &c) in chars.iter().enumerate().take(width) {
                match c {
                    '.' | 'G' | 'S' => {}
                    '@' | 'O' | 'T' | 'W' => {
                        grid.set_cell(Point::new(x, y), Cell::Blocked)?;
                    }
                    // Unknown glyphs are blocked (only `.`, `G`, `S` are passable).
                    _ => {
                        grid.set_cell(Point::new(x, y), Cell::Blocked)?;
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

/// One scenario row from a Moving AI `.scen` file.
///
/// The first line is treated as a header and skipped; `line_index` selects the
/// Nth data line (0-based) after that header.
#[derive(Debug)]
pub struct AtlasScenario {
    pub start: Point,
    pub goal: Point,
    pub optimal_length: f64,
}

impl AtlasScenario {
    /// Loads scenario line `line_index` from one approved logical `.scen` asset.
    ///
    /// # Errors
    ///
    /// Returns [`ArtifactLoadError`] for I/O, decoding, bounds, or field parsing
    /// failures in the selected scenario line.
    pub fn load_line(logical_key: &str, line_index: usize) -> Result<Self, ArtifactLoadError> {
        atlas_asset(logical_key)
            .and_then(|bytes| Self::load_line_reader(Cursor::new(bytes), line_index))
            .map_err(ArtifactLoadError::atlas)
    }

    fn load_line_reader<R: BufRead>(
        mut reader: R,
        line_index: usize,
    ) -> Result<Self, ArtifactDataError> {
        read_capped_line(&mut reader, MAX_ATLAS_SCENARIO_LINE_BYTES)?.ok_or_else(|| {
            ArtifactDataError::empty_collection("Moving AI scenario file", "rows")
        })?;

        for _ in 0..line_index {
            read_capped_line(&mut reader, MAX_ATLAS_SCENARIO_LINE_BYTES)?.ok_or_else(|| {
                ArtifactDataError::out_of_bounds(
                    "Moving AI scenario file",
                    "line_index",
                    crate::ArtifactContractLocation::index(line_index),
                    line_index,
                )
            })?;
        }

        let line =
            read_capped_line(&mut reader, MAX_ATLAS_SCENARIO_LINE_BYTES)?.ok_or_else(|| {
                ArtifactDataError::out_of_bounds(
                    "Moving AI scenario file",
                    "line_index",
                    crate::ArtifactContractLocation::index(line_index),
                    line_index,
                )
            })?;
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 9 {
            return Err(ArtifactDataError::inconsistent_data(
                "Moving AI scenario file",
                "field_count",
                crate::ArtifactContractLocation::index(line_index),
                parts.len(),
            ));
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

/// Loads a map and scenario pair into a [`Grid`], [`SearchRequest`], and optimal-length reference.
///
/// Combines [`AtlasMap::load`] and [`AtlasScenario::load_line`]; returns the
/// third value for benchmark provenance, not solver input validation.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when either the map or the selected scenario
/// line fails to load or parse under the atlas input bounds.
pub fn load_atlas_request(
    map_key: &str,
    scen_key: &str,
    line_index: usize,
) -> Result<(Grid, SearchRequest, f64), ArtifactLoadError> {
    let map = AtlasMap::load(map_key)?;
    let scen = AtlasScenario::load_line(scen_key, line_index)?;

    let request = SearchRequest::new(scen.start, scen.goal);
    Ok((map.grid, request, scen.optimal_length))
}

#[cfg(test)]
mod tests {
    use super::AtlasMap;
    use crate::{
        ArtifactContractError, ArtifactContractLocation, ArtifactDataError, ArtifactLoadError,
    };
    use std::io::Cursor;

    fn parse_map(contents: &str) -> Result<AtlasMap, ArtifactLoadError> {
        AtlasMap::load_reader(Cursor::new(contents.as_bytes())).map_err(ArtifactLoadError::atlas)
    }

    #[test]
    fn load_rejects_oversized_dimensions_without_allocating() {
        let error = parse_map("type octile\nheight 100000\nwidth 100000\nmap\n")
            .expect_err("oversized header should be rejected");
        assert!(matches!(
            error,
            ArtifactLoadError::Atlas {
                source: ArtifactDataError::Contract(contract),
            } if *contract == ArtifactContractError::OutOfBounds {
                artifact: "Moving AI map".into(),
                field: "dimensions".into(),
                location: ArtifactContractLocation::NONE,
                value: "100000x100000".into(),
            }
        ));
    }

    #[test]
    fn load_returns_error_on_value_less_dimension_header() {
        for (name, header) in [
            ("missing-height", "type octile\nheight\nwidth 2\nmap\n"),
            ("missing-width", "type octile\nheight 2\nwidth\nmap\n"),
        ] {
            let error =
                parse_map(header).expect_err("value-less dimension header should be rejected");
            let field = name
                .strip_prefix("missing-")
                .expect("fixture names encode field");
            assert!(matches!(
                error,
                ArtifactLoadError::Atlas {
                    source: ArtifactDataError::Contract(contract),
                } if *contract == ArtifactContractError::MissingRequiredField {
                    artifact: "Moving AI map".into(),
                    field: field.into(),
                }
            ));
        }
    }

    #[test]
    fn load_rejects_overlong_map_row_before_buffering_it() {
        let mut contents = String::from("type octile\nheight 1\nwidth 2\nmap\n");
        contents.push_str(&".".repeat(100_000));
        contents.push('\n');
        let error = parse_map(&contents).expect_err("overlong map row should be rejected");
        assert!(matches!(
            error,
            ArtifactLoadError::Atlas {
                source: ArtifactDataError::Contract(contract),
            } if *contract == ArtifactContractError::OutOfBounds {
                artifact: "Moving AI atlas".into(),
                field: "line_bytes".into(),
                location: ArtifactContractLocation::NONE,
                value: "24".into(),
            }
        ));
    }

    #[test]
    fn load_rejects_overlong_header_line() {
        let mut contents = String::from("type ");
        contents.push_str(&"x".repeat(5_000));
        contents.push('\n');
        let error = parse_map(&contents).expect_err("overlong header line should be rejected");
        assert!(matches!(
            error,
            ArtifactLoadError::Atlas {
                source: ArtifactDataError::Contract(contract),
            } if *contract == ArtifactContractError::OutOfBounds {
                artifact: "Moving AI atlas".into(),
                field: "line_bytes".into(),
                location: ArtifactContractLocation::NONE,
                value: "1024".into(),
            }
        ));
    }

    #[test]
    fn load_accepts_small_trusted_map() {
        let map = parse_map("type octile\nheight 2\nwidth 2\nmap\n..\n.@\n")
            .expect("small map should load");
        assert_eq!(map.width, 2);
        assert_eq!(map.height, 2);
    }
}
