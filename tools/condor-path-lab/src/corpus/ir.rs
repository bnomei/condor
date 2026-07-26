//! Neutral corpus IR v1 record types (Path Lab copy).
//!
//! Duplicated minimally on the harness emitter side — no shared crate and no
//! Cargo edge. Schema authority: `schemas/corpus-ir-v1.schema.json`.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// JSON `schema` field value for every stream.
pub const IR_SCHEMA_ID: &str = "condor-path-lab-corpus-ir";

/// IR format version.
pub const IR_VERSION: u32 = 1;

/// Discriminator for JSONL records on the wire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "record_type", rename_all = "snake_case")]
pub enum IrRecord {
    /// Stream prologue with schema id, version, and pack selection.
    Header(CorpusHeader),
    /// One harness layout with geometry and execution cases.
    SourceItem(SourceItemRecord),
    /// Producer coverage row for one source identity.
    ProducerCoverage(ProducerCoverageRecord),
    /// Mandatory footer with counts and canonical digest.
    End(CorpusEnd),
}

/// First record of every stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorpusHeader {
    /// Must equal [`IR_SCHEMA_ID`].
    pub schema: String,
    /// Must equal [`IR_VERSION`] for this consumer.
    pub version: u32,
    /// Pack ids (or selection labels) the emitter included.
    pub selection: Vec<String>,
}

impl CorpusHeader {
    /// Builds a v1 header with the frozen schema id and version.
    pub fn v1(selection: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            schema: IR_SCHEMA_ID.to_string(),
            version: IR_VERSION,
            selection: selection.into_iter().map(Into::into).collect(),
        }
    }
}

/// Neutral harness source item (no consumer disposition or projection choice).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceItemRecord {
    /// Harness pack id (`ProducerPackSpec.pack_id`).
    pub pack_id: String,
    /// Source grain for this layout.
    pub source_kind: SourceKind,
    /// Stable layout id within the pack (becomes `stable_id` in identities).
    pub layout_id: String,
    /// Geometry facts only; projection choice is registry-owned.
    pub geometry: Geometry,
    /// Execution cases (agents/starts/goals) attached to this layout.
    pub cases: Vec<CaseRecord>,
}

/// Canonical diagnostic identity `(pack_id, source_kind, stable_id)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SourceIdentity {
    /// Harness pack id.
    pub pack_id: String,
    /// Source grain.
    pub source_kind: SourceKind,
    /// Layout id (`SourceItemRecord.layout_id` or coverage `stable_id`).
    pub stable_id: String,
}

impl SourceItemRecord {
    /// Identity used for inventory reconciliation with coverage rows.
    pub fn identity(&self) -> SourceIdentity {
        SourceIdentity {
            pack_id: self.pack_id.clone(),
            source_kind: self.source_kind,
            stable_id: self.layout_id.clone(),
        }
    }
}

/// Harness source grain for a layout or case-bearing item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    /// Moving AI / map asset grain.
    Map,
    /// Scenario pack entry (often many queries per map).
    Scenario,
    /// Self-contained fixture (MAPF, navmesh, weighted cases).
    Fixture,
    /// Continuous polygonal scene.
    Scene,
    /// Initial state of a replanning / dynamic trace (updates stay harness-only).
    TraceInitial,
}

impl SourceKind {
    /// Snake-case wire label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Map => "map",
            Self::Scenario => "scenario",
            Self::Fixture => "fixture",
            Self::Scene => "scene",
            Self::TraceInitial => "trace_initial",
        }
    }
}

/// Geometry payload (harness facts only).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Geometry {
    /// Discrete rectangular grid.
    Grid {
        width: u32,
        height: u32,
        /// Row-major cell codes (walkability / cost encoding owned by emitter).
        cells: Vec<i32>,
        /// Optional cost-model label (for example unit vs weighted).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cost_model: Option<String>,
    },
    /// Continuous free-space polygon scene.
    Polygon {
        bounds: PolygonBounds,
        /// Outer rings of sealed obstacles in source units.
        obstacles: Vec<Vec<Point2f>>,
    },
    /// Convex-cell navmesh as opaque JSON cells/portals (emitter-owned schema).
    Navmesh {
        cells: serde_json::Value,
        portals: serde_json::Value,
    },
}

/// Axis-aligned world bounds for a polygonal scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PolygonBounds {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

/// Continuous 2D point in source units (IR wire form).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2f {
    pub x: f64,
    pub y: f64,
}

/// One execution case on a source layout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaseRecord {
    /// Stable case id within the layout.
    pub case_id: String,
    /// Agents participating in this case (single-agent packs use one).
    pub agents: Vec<AgentRecord>,
}

/// One agent start/goal pair inside a case.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentRecord {
    /// Stable agent id within the case.
    pub agent_id: String,
    /// Start in source coordinate space.
    pub start: Point2f,
    /// Goal in source coordinate space.
    pub goal: Point2f,
}

/// Producer-side coverage of a source identity (independent of consumer disposition).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProducerCoverageRecord {
    pub pack_id: String,
    pub source_kind: SourceKind,
    pub stable_id: String,
    /// Whether the producer enumerates this identity for export consideration.
    pub coverage: ProducerCoverage,
    /// Optional free-text reason when coverage is non-included.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl ProducerCoverageRecord {
    /// Identity shared with [`SourceItemRecord::identity`] for 1:1 reconciliation.
    pub fn identity(&self) -> SourceIdentity {
        SourceIdentity {
            pack_id: self.pack_id.clone(),
            source_kind: self.source_kind,
            stable_id: self.stable_id.clone(),
        }
    }
}

/// Producer enumeration disposition for one identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProducerCoverage {
    /// Present in the stream as a full source item for consumer conversion.
    Included,
    /// Known to harness but not material for Path Lab product export.
    HarnessOnly,
    /// Explicitly outside Path Lab corpus scope.
    OutOfScope,
}

impl ProducerCoverage {
    /// Snake-case wire label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Included => "included",
            Self::HarnessOnly => "harness_only",
            Self::OutOfScope => "out_of_scope",
        }
    }
}

/// Mandatory stream footer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorpusEnd {
    /// Count totals the consumer must match against the body.
    pub record_counts: RecordCounts,
    /// Canonical body digest (`sha256:` + hex); footer itself is not hashed.
    pub canonical_digest: String,
}

/// Aggregate counts for footer reconciliation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RecordCounts {
    pub source_items: u32,
    pub cases: u32,
    pub agents: u32,
    pub coverage_records: u32,
}

/// SHA-256 digester for the canonical stream body (header + non-footer records).
#[derive(Debug, Default)]
pub struct CanonicalDigest {
    hasher: Sha256,
}

impl CanonicalDigest {
    /// Empty digester; call [`Self::update_line`] / [`Self::update_json_record`] then [`Self::finalize`].
    pub fn new() -> Self {
        Self {
            hasher: Sha256::new(),
        }
    }

    /// Feed one canonical JSON line including its trailing newline.
    pub fn update_line(&mut self, line_with_newline: &[u8]) {
        self.hasher.update(line_with_newline);
    }

    /// Feed a serializable non-footer record as one canonical JSON line + `\n`.
    pub fn update_json_record<T: Serialize>(&mut self, value: &T) -> Result<(), serde_json::Error> {
        let mut bytes = serde_json::to_vec(value)?;
        bytes.push(b'\n');
        self.update_line(&bytes);
        Ok(())
    }

    /// Finish as `sha256:` + lowercase hex (footer must not be fed first).
    pub fn finalize(self) -> String {
        format!("sha256:{:x}", self.hasher.finalize())
    }
}

/// Serialize a header as the tagged stream form used on the wire.
///
/// Public for the G5 exporter example; unit tests exercise the digest path now.
#[allow(dead_code)] // G5 consumer/emitter will call these on the wire path.
pub fn header_wire(header: &CorpusHeader) -> Result<serde_json::Value, serde_json::Error> {
    let mut map = serde_json::Map::new();
    map.insert(
        "record_type".into(),
        serde_json::Value::String("header".into()),
    );
    map.insert(
        "schema".into(),
        serde_json::Value::String(header.schema.clone()),
    );
    map.insert(
        "version".into(),
        serde_json::Value::Number(header.version.into()),
    );
    map.insert("selection".into(), serde_json::to_value(&header.selection)?);
    Ok(serde_json::Value::Object(map))
}

/// Serialize a source item with record_type tag.
#[allow(dead_code)] // G5 consumer/emitter will call these on the wire path.
pub fn source_item_wire(item: &SourceItemRecord) -> Result<serde_json::Value, serde_json::Error> {
    let mut v = serde_json::to_value(item)?;
    if let serde_json::Value::Object(ref mut map) = v {
        map.insert(
            "record_type".into(),
            serde_json::Value::String("source_item".into()),
        );
    }
    Ok(v)
}

/// Serialize producer coverage with record_type tag.
#[allow(dead_code)] // G5 consumer/emitter will call these on the wire path.
pub fn coverage_wire(
    coverage: &ProducerCoverageRecord,
) -> Result<serde_json::Value, serde_json::Error> {
    let mut v = serde_json::to_value(coverage)?;
    if let serde_json::Value::Object(ref mut map) = v {
        map.insert(
            "record_type".into(),
            serde_json::Value::String("producer_coverage".into()),
        );
    }
    Ok(v)
}

/// Serialize footer with record_type tag.
#[allow(dead_code)] // G5 consumer/emitter will call these on the wire path.
pub fn end_wire(end: &CorpusEnd) -> Result<serde_json::Value, serde_json::Error> {
    let mut map = serde_json::Map::new();
    map.insert(
        "record_type".into(),
        serde_json::Value::String("end".into()),
    );
    map.insert(
        "record_counts".into(),
        serde_json::to_value(end.record_counts)?,
    );
    map.insert(
        "canonical_digest".into(),
        serde_json::Value::String(end.canonical_digest.clone()),
    );
    Ok(serde_json::Value::Object(map))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_excludes_footer_and_is_stable() {
        let header = CorpusHeader::v1(["grid"]);
        let item = SourceItemRecord {
            pack_id: "pack-a".into(),
            source_kind: SourceKind::Scenario,
            layout_id: "s1".into(),
            geometry: Geometry::Grid {
                width: 2,
                height: 1,
                cells: vec![0, 0],
                cost_model: Some("unit".into()),
            },
            cases: vec![CaseRecord {
                case_id: "s1".into(),
                agents: vec![AgentRecord {
                    agent_id: "a0".into(),
                    start: Point2f { x: 0.0, y: 0.0 },
                    goal: Point2f { x: 1.0, y: 0.0 },
                }],
            }],
        };
        let coverage = ProducerCoverageRecord {
            pack_id: "pack-a".into(),
            source_kind: SourceKind::Scenario,
            stable_id: "s1".into(),
            coverage: ProducerCoverage::Included,
            reason: None,
        };

        let mut d1 = CanonicalDigest::new();
        d1.update_json_record(&header_wire(&header).unwrap())
            .unwrap();
        d1.update_json_record(&source_item_wire(&item).unwrap())
            .unwrap();
        d1.update_json_record(&coverage_wire(&coverage).unwrap())
            .unwrap();
        let dig1 = d1.finalize();

        let mut d2 = CanonicalDigest::new();
        d2.update_json_record(&header_wire(&header).unwrap())
            .unwrap();
        d2.update_json_record(&source_item_wire(&item).unwrap())
            .unwrap();
        d2.update_json_record(&coverage_wire(&coverage).unwrap())
            .unwrap();
        // Footer must not affect digest computation of body.
        let _footer = end_wire(&CorpusEnd {
            record_counts: RecordCounts {
                source_items: 1,
                cases: 1,
                agents: 1,
                coverage_records: 1,
            },
            canonical_digest: dig1.clone(),
        })
        .unwrap();
        let dig2 = d2.finalize();

        assert_eq!(dig1, dig2);
        assert!(dig1.starts_with("sha256:"));
        assert_eq!(dig1.len(), "sha256:".len() + 64);
    }
}
