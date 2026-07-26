//! Parse and verify corpus IR v1 JSONL streams.

use std::io::{BufRead, Write};

use serde::Deserialize;
use sha2::{Digest, Sha256};
use thiserror::Error;

use super::ir::{
    AgentRecord, CaseRecord, Geometry, IR_SCHEMA_ID, IR_VERSION, Point2f, PolygonBounds,
    ProducerCoverage, RecordCounts, SourceItemRecord, SourceKind,
};

/// Stream validation errors (Path Lab side only).
#[derive(Debug, Error)]
pub enum StreamError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unknown IR schema {0:?}")]
    UnknownSchema(String),
    #[error("unsupported IR version {0}")]
    UnsupportedVersion(u32),
    #[error("missing CorpusEnd footer")]
    MissingFooter,
    #[error("duplicate CorpusEnd footer")]
    DuplicateFooter,
    #[error("records after CorpusEnd")]
    TrailingRecords,
    #[error("count mismatch: stream {got:?} vs footer {expected:?}")]
    CountMismatch {
        got: RecordCounts,
        expected: RecordCounts,
    },
    #[error("canonical digest mismatch: stream {got} footer {expected}")]
    DigestMismatch { got: String, expected: String },
    #[error("empty stream")]
    Empty,
    #[error("{0}")]
    Semantic(String),
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct WireHeader {
    record_type: String,
    schema: String,
    version: u32,
    selection: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct WireSourceItem {
    record_type: String,
    pack_id: String,
    source_kind: String,
    layout_id: String,
    geometry: WireGeometry,
    cases: Vec<WireCase>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum WireGeometry {
    Grid {
        width: u32,
        height: u32,
        cells: Vec<i32>,
        #[serde(default)]
        cost_model: Option<String>,
    },
    Polygon {
        bounds: WireBounds,
        obstacles: Vec<Vec<WirePoint>>,
    },
    Navmesh {
        cells: serde_json::Value,
        portals: serde_json::Value,
    },
}

#[derive(Debug, Deserialize)]
struct WireBounds {
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

#[derive(Debug, Deserialize)]
struct WirePoint {
    x: f64,
    y: f64,
}

#[derive(Debug, Deserialize)]
struct WireCase {
    case_id: String,
    agents: Vec<WireAgent>,
}

#[derive(Debug, Deserialize)]
struct WireAgent {
    agent_id: String,
    start: WirePoint,
    goal: WirePoint,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct WireCoverage {
    record_type: String,
    pack_id: String,
    source_kind: String,
    stable_id: String,
    coverage: String,
    #[serde(default)]
    reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct WireEnd {
    record_type: String,
    record_counts: RecordCounts,
    canonical_digest: String,
}

/// Fully parsed IR stream body after digest and footer reconciliation.
#[derive(Debug)]
pub struct ParsedStream {
    /// Pack selection from the stream header.
    pub selection: Vec<String>,
    /// Included source items (geometry + cases).
    pub items: Vec<SourceItemRecord>,
    /// Producer coverage rows (may include non-export identities).
    pub coverage: Vec<CoverageRow>,
    /// Canonical body digest (`sha256:` + hex).
    pub digest: String,
    /// Footer counts after validation against the body.
    pub counts: RecordCounts,
}

/// Normalized producer coverage row from the stream.
#[derive(Debug, Clone)]
pub struct CoverageRow {
    pub pack_id: String,
    pub source_kind: SourceKind,
    pub stable_id: String,
    pub coverage: ProducerCoverage,
    pub reason: Option<String>,
}

/// Read and verify a complete IR stream from `reader`.
pub fn parse_stream(reader: &mut dyn BufRead) -> Result<ParsedStream, StreamError> {
    let mut lines = Vec::new();
    for line in reader.lines() {
        let line = line?;
        if !line.trim().is_empty() {
            lines.push(line);
        }
    }
    if lines.is_empty() {
        return Err(StreamError::Empty);
    }

    let mut digest = Sha256::new();
    let mut items = Vec::new();
    let mut coverage = Vec::new();
    let mut selection = Vec::new();
    let mut saw_header = false;
    let mut footer: Option<WireEnd> = None;
    let mut counts = RecordCounts::default();

    for (idx, line) in lines.iter().enumerate() {
        let value: serde_json::Value = serde_json::from_str(line)?;
        let rtype = value
            .get("record_type")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        if rtype == "end" {
            if footer.is_some() {
                return Err(StreamError::DuplicateFooter);
            }
            footer = Some(serde_json::from_value(value)?);
            if idx + 1 != lines.len() {
                return Err(StreamError::TrailingRecords);
            }
            continue;
        }

        // Non-footer lines participate in digest
        digest.update(line.as_bytes());
        digest.update(b"\n");

        match rtype {
            "header" => {
                let h: WireHeader = serde_json::from_value(value)?;
                if h.schema != IR_SCHEMA_ID {
                    return Err(StreamError::UnknownSchema(h.schema));
                }
                if h.version != IR_VERSION {
                    return Err(StreamError::UnsupportedVersion(h.version));
                }
                selection = h.selection;
                saw_header = true;
            }
            "source_item" => {
                let item: WireSourceItem = serde_json::from_value(value)?;
                let parsed = to_source_item(item)?;
                counts.source_items += 1;
                counts.cases += parsed.cases.len() as u32;
                counts.agents += parsed
                    .cases
                    .iter()
                    .map(|c| c.agents.len() as u32)
                    .sum::<u32>();
                items.push(parsed);
            }
            "producer_coverage" => {
                let cov: WireCoverage = serde_json::from_value(value)?;
                counts.coverage_records += 1;
                coverage.push(CoverageRow {
                    pack_id: cov.pack_id,
                    source_kind: parse_kind(&cov.source_kind)?,
                    stable_id: cov.stable_id,
                    coverage: parse_coverage(&cov.coverage)?,
                    reason: cov.reason,
                });
            }
            other => {
                return Err(StreamError::Semantic(format!(
                    "unknown record_type {other:?}"
                )));
            }
        }
    }

    if !saw_header {
        return Err(StreamError::Semantic("missing header".into()));
    }
    let footer = footer.ok_or(StreamError::MissingFooter)?;
    let got_digest = format!("sha256:{:x}", digest.finalize());
    if got_digest != footer.canonical_digest {
        return Err(StreamError::DigestMismatch {
            got: got_digest,
            expected: footer.canonical_digest,
        });
    }
    if counts != footer.record_counts {
        return Err(StreamError::CountMismatch {
            got: counts,
            expected: footer.record_counts,
        });
    }

    Ok(ParsedStream {
        selection,
        items,
        coverage,
        digest: footer.canonical_digest,
        counts: footer.record_counts,
    })
}

fn parse_kind(s: &str) -> Result<SourceKind, StreamError> {
    match s {
        "map" => Ok(SourceKind::Map),
        "scenario" => Ok(SourceKind::Scenario),
        "fixture" => Ok(SourceKind::Fixture),
        "scene" => Ok(SourceKind::Scene),
        "trace_initial" => Ok(SourceKind::TraceInitial),
        other => Err(StreamError::Semantic(format!(
            "unknown source_kind {other}"
        ))),
    }
}

fn parse_coverage(s: &str) -> Result<ProducerCoverage, StreamError> {
    match s {
        "included" => Ok(ProducerCoverage::Included),
        "harness_only" => Ok(ProducerCoverage::HarnessOnly),
        "out_of_scope" => Ok(ProducerCoverage::OutOfScope),
        other => Err(StreamError::Semantic(format!("unknown coverage {other}"))),
    }
}

fn to_source_item(item: WireSourceItem) -> Result<SourceItemRecord, StreamError> {
    Ok(SourceItemRecord {
        pack_id: item.pack_id,
        source_kind: parse_kind(&item.source_kind)?,
        layout_id: item.layout_id,
        geometry: match item.geometry {
            WireGeometry::Grid {
                width,
                height,
                cells,
                cost_model,
            } => Geometry::Grid {
                width,
                height,
                cells,
                cost_model,
            },
            WireGeometry::Polygon { bounds, obstacles } => Geometry::Polygon {
                bounds: PolygonBounds {
                    min_x: bounds.min_x,
                    min_y: bounds.min_y,
                    max_x: bounds.max_x,
                    max_y: bounds.max_y,
                },
                obstacles: obstacles
                    .into_iter()
                    .map(|ring| {
                        ring.into_iter()
                            .map(|p| Point2f { x: p.x, y: p.y })
                            .collect()
                    })
                    .collect(),
            },
            WireGeometry::Navmesh { cells, portals } => Geometry::Navmesh { cells, portals },
        },
        cases: item
            .cases
            .into_iter()
            .map(|c| CaseRecord {
                case_id: c.case_id,
                agents: c
                    .agents
                    .into_iter()
                    .map(|a| AgentRecord {
                        agent_id: a.agent_id,
                        start: Point2f {
                            x: a.start.x,
                            y: a.start.y,
                        },
                        goal: Point2f {
                            x: a.goal.x,
                            y: a.goal.y,
                        },
                    })
                    .collect(),
            })
            .collect(),
    })
}

/// Write a tiny synthetic IR stream for pipeline tests (not harness loaders).
pub fn write_synthetic_grid_stream(out: &mut dyn Write) -> Result<(), StreamError> {
    use super::ir::{
        CanonicalDigest, CorpusHeader, ProducerCoverageRecord, coverage_wire, end_wire,
        header_wire, source_item_wire,
    };

    let header = CorpusHeader::v1(["grid"]);
    let item = SourceItemRecord {
        pack_id: "scenario-pack-v0-alpha".into(),
        source_kind: SourceKind::Scenario,
        layout_id: "synthetic-tiny".into(),
        geometry: Geometry::Grid {
            width: 3,
            height: 1,
            cells: vec![0, 0, 0],
            cost_model: Some("unit".into()),
        },
        cases: vec![CaseRecord {
            case_id: "synthetic-tiny".into(),
            agents: vec![AgentRecord {
                agent_id: "a0".into(),
                start: Point2f { x: 0.0, y: 0.0 },
                goal: Point2f { x: 2.0, y: 0.0 },
            }],
        }],
    };
    let cov = ProducerCoverageRecord {
        pack_id: "scenario-pack-v0-alpha".into(),
        source_kind: SourceKind::Scenario,
        stable_id: "synthetic-tiny".into(),
        coverage: ProducerCoverage::Included,
        reason: None,
    };

    let mut dig = CanonicalDigest::new();
    for value in [
        header_wire(&header)?,
        source_item_wire(&item)?,
        coverage_wire(&cov)?,
    ] {
        let mut bytes = serde_json::to_vec(&value)?;
        bytes.push(b'\n');
        dig.update_line(&bytes);
        out.write_all(&bytes)?;
    }
    let end = super::ir::CorpusEnd {
        record_counts: RecordCounts {
            source_items: 1,
            cases: 1,
            agents: 1,
            coverage_records: 1,
        },
        canonical_digest: dig.finalize(),
    };
    let mut bytes = serde_json::to_vec(&end_wire(&end)?)?;
    bytes.push(b'\n');
    out.write_all(&bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn synthetic_stream_round_trips() {
        let mut buf = Vec::new();
        write_synthetic_grid_stream(&mut buf).unwrap();
        let mut cursor = Cursor::new(buf);
        let parsed = parse_stream(&mut cursor).unwrap();
        assert_eq!(parsed.items.len(), 1);
        assert_eq!(parsed.coverage.len(), 1);
        assert_eq!(parsed.counts.source_items, 1);
    }

    #[test]
    fn missing_footer_fails() {
        let data = r#"{"record_type":"header","schema":"condor-path-lab-corpus-ir","version":1,"selection":["grid"]}
"#;
        let err = parse_stream(&mut Cursor::new(data.as_bytes())).unwrap_err();
        assert!(matches!(err, StreamError::MissingFooter));
    }
}
