//! LDtk project session: world resolution, active surface, and atomic save.
//!
//! [`WorldSession`] is the mutable document root for Path Lab: one resolved
//! process-world (implicit root levels or sole explicit world), level handles
//! (embedded or external), the active IntGrid surface, patch history, and
//! assignment state. Saves are atomic and revision-checked so concurrent disk
//! edits fail closed instead of silently overwriting.

use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

use serde_json::{Value, json};

use super::{
    AssignmentConfig, AssignmentState, DocumentError, DocumentPatch, PatchHistory, ResolvedGoal,
    SourceRevision, apply_patch, canonicalize_external_path, invert_patch, load_external_level,
    schema::{hash_bytes, validate_level_value, validate_project_value},
};

/// How the one process-world was resolved from the project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldScope {
    /// Project uses root `levels` without an explicit multi-world layout.
    ImplicitRootLevels,
    /// Exactly one explicit world was selected as the process world.
    SoleExplicitWorld {
        /// World iid.
        iid: String,
        /// World identifier string.
        identifier: String,
    },
}

/// Storage ownership for a level under the resolved world.
#[derive(Debug, Clone)]
pub enum LevelStorage {
    /// Level JSON lives inside the root `.ldtk` project.
    Embedded,
    /// Level body is an external `.ldtkl` with its own revision stamp.
    External {
        /// Absolute path to the external level file.
        path: PathBuf,
        /// Captured revision for conflict detection on save.
        revision: SourceRevision,
    },
}

/// Handle to one level under the session world.
#[derive(Debug, Clone)]
pub struct LevelHandle {
    /// LDtk level identifier.
    pub identifier: String,
    /// LDtk level iid.
    pub iid: String,
    /// LDtk numeric uid.
    pub uid: i64,
    /// Embedded vs external storage for this level's body.
    pub storage: LevelStorage,
    /// JSON pointer to this level's embedded/header row in the root project.
    ///
    /// Explicit worlds own their levels beneath `/worlds/0/levels`; they are
    /// not aliases for the root `levels` array.
    pub root_pointer: String,
}

/// RGB color from an IntGrid definition or level background.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    /// Red channel 0..=255.
    pub r: u8,
    /// Green channel 0..=255.
    pub g: u8,
    /// Blue channel 0..=255.
    pub b: u8,
}

impl Rgb {
    /// Constructs an opaque RGB triple for heat tint and level backgrounds.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Parses `#RRGGBB` or `RRGGBB` (optional leading `#`, trimmed whitespace).
    ///
    /// Used for IntGrid value colors and level `__bgColor` / `bgColor` fields.
    pub fn parse_hex(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('#');
        if s.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }
}

/// Semantic class for one IntGrid value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerrainKind {
    /// Impassable cell for discrete grid projection.
    Blocked,
    /// Passable cell with optional height band and positive traversal cost.
    Walkable {
        /// Authored height band (0 when unset).
        height: u32,
        /// Positive per-cell traversal cost for weighted solvers.
        cost: u32,
    },
}

/// Authored IntGrid value definition: optional identifier, LDtk color, and
/// auto-derived or placeholder [`TerrainKind`].
///
/// Colors always come from the project layer def for heat tint. Semantic
/// walkability/cost is resolved separately: auto identifiers
/// (`Blocked`, `Walkable`, `Walkable_H{n}_C{m}`), session manual overrides, or
/// the corpus convention that a bare positive IntGrid value is its walk cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainClass {
    /// Optional LDtk IntGrid value identifier used for auto terrain derivation.
    pub identifier: Option<String>,
    /// Layer-def color used for heat-tint rendering.
    pub color: Rgb,
    /// Resolved walkability/cost semantics for projection.
    pub kind: TerrainKind,
}

/// Session-only mapping from authored IntGrid integers to terrain classes.
#[derive(Debug, Clone, Default)]
pub struct IntGridValueMapping {
    pub classes: BTreeMap<i32, TerrainClass>,
    /// Manual overrides (session-only).
    pub manual: BTreeMap<i32, TerrainKind>,
}

impl IntGridValueMapping {
    /// Resolve an IntGrid cell value to terrain.
    ///
    /// Order: session manual override → empty `0` (open cost 1) → auto
    /// identifiers on project defs → **value-as-cost** for any remaining
    /// positive integer (weighted corpus packs stamp cost into the cell value
    /// without always registering `Walkable_H*_C*` defs).
    pub fn resolve(&self, value: i32) -> Option<TerrainKind> {
        if let Some(kind) = self.manual.get(&value) {
            return Some(kind.clone());
        }
        if value == 0 {
            return Some(TerrainKind::Walkable { height: 0, cost: 1 });
        }
        if let Some(class) = self.classes.get(&value)
            && let Some(kind) = auto_terrain_kind(class.identifier.as_deref())
        {
            return Some(kind);
        }
        // In-between glue for transported harness levels: keep LDtk cells as
        // authored; treat unmapped positive values as walkable with cost=value.
        if value > 0 {
            return Some(TerrainKind::Walkable {
                height: 0,
                cost: value as u32,
            });
        }
        None
    }

    /// Heat-tint color for an IntGrid cell value.
    ///
    /// Value `0` uses the level background (or class color when defined);
    /// unknown non-zero values fall back to a neutral gray.
    pub fn color(&self, value: i32, level_bg: Rgb) -> Rgb {
        if value == 0 {
            return self.classes.get(&0).map(|c| c.color).unwrap_or(level_bg);
        }
        self.classes
            .get(&value)
            .map(|c| c.color)
            .unwrap_or(Rgb::new(40, 40, 40))
    }

    /// Ensures every IntGrid value present in the layer CSV can resolve to terrain.
    ///
    /// Negative values (invalid for value-as-cost) still fail closed until a
    /// manual override exists.
    pub fn is_complete_for(&self, present: &BTreeSet<i32>) -> Result<(), String> {
        for value in present {
            if self.resolve(*value).is_none() {
                return Err(format!(
                    "IntGrid value {value} has no auto, manual, or value-as-cost terrain mapping"
                ));
            }
        }
        Ok(())
    }

    /// True when every present walkable value has cost 1 (blocked cells ignored).
    ///
    /// Unmapped present values make this false so solvers do not assume uniform cost.
    pub fn all_unit_cost(&self, present: &BTreeSet<i32>) -> bool {
        present.iter().all(|v| match self.resolve(*v) {
            Some(TerrainKind::Walkable { cost, .. }) => cost == 1,
            Some(TerrainKind::Blocked) => true,
            None => false,
        })
    }

    /// Walkable IntGrid values ordered by `(height, cost, value)` for paint cycling.
    ///
    /// Always includes empty `0` when no other walkable entry supplies it.
    pub fn walkable_cycle_order(&self) -> Vec<i32> {
        let mut items: Vec<(u32, u32, i32)> = Vec::new();
        let mut seen = BTreeSet::new();
        for value in self
            .classes
            .keys()
            .copied()
            .chain(self.manual.keys().copied())
        {
            if !seen.insert(value) {
                continue;
            }
            if let Some(TerrainKind::Walkable { height, cost }) = self.resolve(value) {
                items.push((height, cost, value));
            }
        }
        if !items.iter().any(|(_, _, v)| *v == 0) {
            items.push((0, 1, 0));
        }
        items.sort_unstable();
        items.into_iter().map(|(_, _, v)| v).collect()
    }

    /// Smallest IntGrid value that resolves as blocked, if any.
    ///
    /// Used as the default blocked paint value when the user cycles terrain.
    pub fn lowest_blocked(&self) -> Option<i32> {
        self.classes
            .keys()
            .copied()
            .chain(self.manual.keys().copied())
            .filter(|value| matches!(self.resolve(*value), Some(TerrainKind::Blocked)))
            .min()
    }
}

/// View of one entity instance on the active level.
#[derive(Debug, Clone)]
pub struct EntityView {
    pub iid: String,
    pub identifier: String,
    pub level_iid: String,
    pub world_iid: Option<String>,
    pub px: (i64, i64),
    pub grid: (i64, i64),
    pub pivot: (f64, f64),
    pub width: i64,
    pub height: i64,
    pub fields: Vec<FieldView>,
}

/// One entity field instance with def metadata needed for safe patch validation.
///
/// `value` is LDtk `__value`; `real_editor_values` must stay coherent with it
/// on writes. Array bounds and nullability come from the entity field def.
#[derive(Debug, Clone)]
pub struct FieldView {
    pub identifier: String,
    pub type_name: String,
    pub def_uid: i64,
    pub can_be_null: bool,
    pub is_array: bool,
    pub array_min_length: Option<usize>,
    pub array_max_length: Option<usize>,
    pub value: Option<Value>,
    pub real_editor_values: Value,
}

/// Typed read model for the active level surface.
///
/// Grid fields are always present for canvas sizing, but
/// [`ActiveSurface::has_authored_int_grid`] is false when the level has no
/// IntGrid layer (polygon/navmesh-only continuous surfaces). Projection and
/// grid solvers must require an authored IntGrid; a blank canvas must not act
/// as a carrier grid for compatibility.
#[derive(Debug, Clone)]
pub struct ActiveSurface {
    pub level_iid: String,
    pub level_identifier: String,
    pub px_wid: i64,
    pub px_hei: i64,
    pub bg_color: Rgb,
    /// True only when the level owns an IntGrid layer in LDtk.
    pub has_authored_int_grid: bool,
    pub grid_size: i64,
    pub grid_width: i64,
    pub grid_height: i64,
    pub layer_offset: (i64, i64),
    pub int_grid_layer_iid: String,
    pub int_grid_csv: Vec<i32>,
    pub value_mapping: IntGridValueMapping,
    pub entities: Vec<EntityView>,
    pub present_values: BTreeSet<i32>,
    /// Hard generated contract when `CorpusSchemaVersion` is present.
    pub contract: Option<crate::corpus::LevelContract>,
    /// Soft LevelMeta when any meta field is present on a generated level.
    pub meta: Option<crate::corpus::LevelMeta>,
    /// Parse / contract diagnostics (strict for generated, soft for legacy).
    pub diagnostics: Vec<String>,
}

/// Level-aware identity for prepared/replanner/flow/TRA* session owners.
///
/// Level switches do not bump [`WorldSession::document_revision`]. Cache keys
/// must therefore include `level_iid` so state from level A cannot be reused on
/// level B at the same document revision.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SurfaceKey {
    /// Epoch for this open project session (bumps on open/reload).
    pub project_epoch: u64,
    /// Active level iid.
    pub level_iid: String,
    /// Geometry/document revision from [`WorldSession::document_revision`].
    pub document_revision: u64,
}

impl SurfaceKey {
    /// Short diagnostic form for reports and status lines.
    pub fn label(&self) -> String {
        format!(
            "epoch={} level={} doc={}",
            self.project_epoch, self.level_iid, self.document_revision
        )
    }
}

/// One loaded LDtk project resolved to a single world scope.
#[derive(Debug)]
pub struct WorldSession {
    pub root_path: PathBuf,
    pub project_dir: PathBuf,
    pub root_revision: SourceRevision,
    pub project: Value,
    pub scope: WorldScope,
    pub levels: Vec<LevelHandle>,
    pub active_level: usize,
    /// External level JSON roots keyed by level iid.
    pub external_docs: BTreeMap<String, Value>,
    /// Geometry revision for the loaded project; does not change on level switch.
    pub document_revision: u64,
    /// Open/reload epoch for [`SurfaceKey`] (distinct from document revision).
    pub project_epoch: u64,
    pub undo: PatchHistory,
    /// Which storage document is dirty, if any (`None` = clean).
    pub dirty_owner: Option<DirtyOwner>,
    pub assignment: AssignmentState,
    /// IntGrid interpretation belongs to this process only and is never
    /// serialized into LDtk.
    pub manual_int_grid_mapping: BTreeMap<i32, TerrainKind>,
}

/// Which on-disk document currently owns unsaved edits in this session.
///
/// At most one owner is dirty at a time. Embedded levels dirty the root
/// project; external `.ldtkl` levels dirty only that file. Level switches and
/// cross-owner patches refuse while dirty (`DocumentError::DirtySwitch`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DirtyOwner {
    /// Unsaved edits belong to the root `.ldtk` project (embedded levels).
    Root,
    /// Unsaved edits belong to one external `.ldtkl` level body.
    External {
        /// Level iid whose external file is dirty.
        level_iid: String,
    },
}

/// Resolves startup path: positional → `CONDOR_PATH_LAB_WORLD` → `./world.ldtk`.
pub fn resolve_project_path(positional: Option<&str>) -> Result<PathBuf, DocumentError> {
    if let Some(path) = positional {
        return Ok(PathBuf::from(path));
    }
    if let Ok(path) = env::var("CONDOR_PATH_LAB_WORLD")
        && !path.trim().is_empty()
    {
        return Ok(PathBuf::from(path));
    }
    let default = PathBuf::from("./world.ldtk");
    if default.exists() {
        return Ok(default);
    }
    Err(DocumentError::MissingProjectPath)
}

impl WorldSession {
    /// Loads a project, resolves world scope, and activates the first level.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DocumentError> {
        let root_path = fs::canonicalize(path.as_ref()).map_err(|source| DocumentError::Io {
            path: path.as_ref().to_path_buf(),
            source,
        })?;
        let bytes = fs::read(&root_path).map_err(|source| DocumentError::Io {
            path: root_path.clone(),
            source,
        })?;
        let project: Value =
            serde_json::from_slice(&bytes).map_err(|source| DocumentError::Json {
                path: root_path.clone(),
                source,
            })?;
        let version = project
            .get("jsonVersion")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if version != "1.5.3" {
            return Err(DocumentError::Version {
                found: version.to_string(),
            });
        }
        // World cardinality is Path Lab's own top-level contract and should
        // produce its precise error even when an unsupported multi-world file
        // also has schema problems elsewhere.
        let _ = resolve_world_scope(&project)?;
        validate_project_value(&project)?;
        validate_project_semantics(&project)?;

        let project_dir = root_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let (scope, level_values) = resolve_world_scope(&project)?;
        let mut levels = Vec::new();
        let mut external_docs = BTreeMap::new();
        let mut seen_external = BTreeSet::new();

        let embedded_base = match &scope {
            WorldScope::ImplicitRootLevels => "/levels",
            WorldScope::SoleExplicitWorld { .. } => "/worlds/0/levels",
        };
        for (root_index, level) in level_values.iter().enumerate() {
            let identifier = level
                .get("identifier")
                .and_then(|v| v.as_str())
                .unwrap_or("Level")
                .to_string();
            let iid = level
                .get("iid")
                .and_then(|v| v.as_str())
                .ok_or_else(|| DocumentError::Semantic("level missing iid".into()))?
                .to_string();
            let uid = level.get("uid").and_then(|v| v.as_i64()).unwrap_or(0);
            let storage = if let Some(rel) = level.get("externalRelPath").and_then(|v| v.as_str()) {
                if !rel.is_empty() {
                    let path = canonicalize_external_path(&project_dir, rel)?;
                    let key = path.to_string_lossy().to_string();
                    if !seen_external.insert(key) {
                        return Err(DocumentError::Semantic(format!(
                            "duplicate external level destination: {}",
                            path.display()
                        )));
                    }
                    let (doc, revision) = load_external_level(&path)?;
                    // Identity check: external iid must match header.
                    let ext_iid = doc.get("iid").and_then(|v| v.as_str()).unwrap_or("");
                    if ext_iid != iid {
                        return Err(DocumentError::Semantic(format!(
                            "external level iid {ext_iid} does not match root header {iid}"
                        )));
                    }
                    let ext_uid = doc.get("uid").and_then(|value| value.as_i64());
                    if ext_uid != Some(uid) {
                        return Err(DocumentError::Semantic(format!(
                            "external level uid {:?} does not match root header {uid}",
                            ext_uid
                        )));
                    }
                    let ext_identifier = doc.get("identifier").and_then(|value| value.as_str());
                    if ext_identifier != Some(identifier.as_str()) {
                        return Err(DocumentError::Semantic(format!(
                            "external level identifier {:?} does not match root header {identifier}",
                            ext_identifier
                        )));
                    }
                    external_docs.insert(iid.clone(), doc);
                    LevelStorage::External { path, revision }
                } else {
                    LevelStorage::Embedded
                }
            } else {
                LevelStorage::Embedded
            };
            levels.push(LevelHandle {
                identifier,
                iid,
                uid,
                storage,
                root_pointer: format!("{embedded_base}/{root_index}"),
            });
        }

        if levels.is_empty() {
            return Err(DocumentError::Semantic(
                "resolved world contains no levels".into(),
            ));
        }

        let root_revision = SourceRevision::capture(&root_path)?;
        let mut session = Self {
            root_path,
            project_dir,
            root_revision,
            project,
            scope,
            levels,
            active_level: 0,
            external_docs,
            document_revision: 1,
            project_epoch: 1,
            undo: PatchHistory::default(),
            dirty_owner: None,
            assignment: AssignmentState::new(AssignmentConfig::default(), random_seed()),
            manual_int_grid_mapping: BTreeMap::new(),
        };
        session.refresh_assignments()?;
        Ok(session)
    }

    /// Handle for the currently selected level under the resolved world.
    pub fn active_handle(&self) -> &LevelHandle {
        &self.levels[self.active_level]
    }

    /// Level-aware surface identity for solver session cache keys.
    pub fn surface_key(&self) -> SurfaceKey {
        SurfaceKey {
            project_epoch: self.project_epoch,
            level_iid: self.active_handle().iid.clone(),
            document_revision: self.document_revision,
        }
    }

    /// Assignment/case revision, independent of geometry [`SurfaceKey`].
    pub fn case_revision(&self) -> u64 {
        self.assignment.revision
    }

    /// True when any owning document has unsaved in-memory patches.
    pub fn is_dirty(&self) -> bool {
        self.dirty_owner.is_some()
    }

    /// Returns the JSON document that owns the active level body (read-only).
    ///
    /// Embedded levels are pointed inside the root project; external levels
    /// come from `external_docs`.
    pub fn active_level_value(&self) -> Result<&Value, DocumentError> {
        let handle = self.active_handle();
        match &handle.storage {
            LevelStorage::Embedded => self
                .project
                .pointer(&handle.root_pointer)
                .ok_or_else(|| DocumentError::Semantic("embedded level pointer missing".into())),
            LevelStorage::External { .. } => self
                .external_docs
                .get(&handle.iid)
                .ok_or_else(|| DocumentError::Semantic("external level doc missing".into())),
        }
    }

    fn active_level_value_mut(&mut self) -> Result<&mut Value, DocumentError> {
        let handle = &self.levels[self.active_level];
        match &handle.storage {
            LevelStorage::Embedded => self
                .project
                .pointer_mut(&handle.root_pointer)
                .ok_or_else(|| DocumentError::Semantic("embedded level pointer missing".into())),
            LevelStorage::External { .. } => {
                let iid = handle.iid.clone();
                self.external_docs
                    .get_mut(&iid)
                    .ok_or_else(|| DocumentError::Semantic("external level doc missing".into()))
            }
        }
    }

    /// Activates a level by index under the session world.
    ///
    /// Refuses when another level's document is dirty. Refreshes Agent→Goal
    /// assignment against the new surface.
    pub fn select_level(&mut self, index: usize) -> Result<(), DocumentError> {
        if index >= self.levels.len() {
            return Err(DocumentError::Semantic(format!(
                "level index {index} out of range"
            )));
        }
        if self.is_dirty() && index != self.active_level {
            return Err(DocumentError::DirtySwitch);
        }
        self.active_level = index;
        self.refresh_assignments()?;
        Ok(())
    }

    /// Builds a typed read model of the active IntGrid layer, entities, and mapping.
    ///
    /// Session-only manual IntGrid overrides are merged into the value mapping;
    /// they never appear in the LDtk JSON tree.
    pub fn active_surface(&self) -> Result<ActiveSurface, DocumentError> {
        let handle = self.active_handle();
        let level = self.active_level_value()?;
        build_active_surface(
            &self.project,
            level,
            handle,
            &self.manual_int_grid_mapping,
            match &self.scope {
                WorldScope::ImplicitRootLevels => None,
                WorldScope::SoleExplicitWorld { iid, .. } => Some(iid.as_str()),
            },
        )
    }

    /// Validates and applies a [`DocumentPatch`] to the active level document.
    ///
    /// Sets `dirty_owner` for the active storage, pushes the forward patch onto
    /// the undo stack (clearing redo), bumps `document_revision`, and
    /// re-resolves Agent→Goal assignments. Does not write to disk.
    pub fn apply(&mut self, patch: DocumentPatch) -> Result<(), DocumentError> {
        self.validate_patch_for_active(&patch)?;
        self.ensure_dirty_owner_for_active()?;
        let level = self.active_level_value_mut()?;
        apply_patch(level, &patch).map_err(DocumentError::Semantic)?;
        self.undo.push(patch);
        self.document_revision = self.document_revision.wrapping_add(1);
        self.refresh_assignments()?;
        Ok(())
    }

    /// Inverts and applies the latest undo patch; returns `false` if the stack is empty.
    ///
    /// Leaves `dirty_owner` set until save or discard even if the undo stack
    /// becomes empty (in-memory history is not a disk-identity proof).
    pub fn undo(&mut self) -> Result<bool, DocumentError> {
        let Some(patch) = self.undo.pop_undo() else {
            return Ok(false);
        };
        let inverted = invert_patch(&patch);
        let level = self.active_level_value_mut()?;
        apply_patch(level, &inverted).map_err(DocumentError::Semantic)?;
        self.undo.record_undo_result(patch);
        self.document_revision = self.document_revision.wrapping_add(1);
        if self.undo.is_empty() {
            // Still dirty until save/discard if we had other changes — undo stack empty means clean memory if we started clean.
            // Keep dirty_owner until save; history empty after full undo still leaves dirty if not saved from disk identity.
            // Spec: undo restores values; dirty remains until save/discard matching disk.
        }
        self.refresh_assignments()?;
        Ok(true)
    }

    /// Re-applies the latest redo patch; returns `false` if the redo stack is empty.
    pub fn redo(&mut self) -> Result<bool, DocumentError> {
        let Some(patch) = self.undo.pop_redo() else {
            return Ok(false);
        };
        let level = self.active_level_value_mut()?;
        apply_patch(level, &patch).map_err(DocumentError::Semantic)?;
        self.undo.record_redo_result(patch);
        self.document_revision = self.document_revision.wrapping_add(1);
        self.refresh_assignments()?;
        Ok(true)
    }

    /// Reloads the dirty owning document from disk, clears history, and drops dirty state.
    ///
    /// Root dirty reloads the project JSON; external dirty reloads that `.ldtkl`.
    /// Assignment config/seed and manual IntGrid mapping are not reset here
    /// (only the LDtk tree is restored).
    pub fn discard(&mut self) -> Result<(), DocumentError> {
        // Reload the dirty owning document from disk.
        match self.dirty_owner.clone() {
            None => {}
            Some(DirtyOwner::Root) => {
                let bytes = fs::read(&self.root_path).map_err(|source| DocumentError::Io {
                    path: self.root_path.clone(),
                    source,
                })?;
                self.project =
                    serde_json::from_slice(&bytes).map_err(|source| DocumentError::Json {
                        path: self.root_path.clone(),
                        source,
                    })?;
                self.root_revision = SourceRevision::capture(&self.root_path)?;
            }
            Some(DirtyOwner::External { level_iid }) => {
                let handle = self
                    .levels
                    .iter()
                    .find(|l| l.iid == level_iid)
                    .ok_or_else(|| {
                        DocumentError::Semantic("dirty external level missing".into())
                    })?;
                if let LevelStorage::External { path, .. } = &handle.storage {
                    let path = path.clone();
                    let (doc, revision) = load_external_level(&path)?;
                    self.external_docs.insert(level_iid.clone(), doc);
                    if let Some(level) = self.levels.iter_mut().find(|l| l.iid == level_iid) {
                        level.storage = LevelStorage::External { path, revision };
                    }
                }
            }
        }
        self.dirty_owner = None;
        self.undo.clear();
        self.document_revision = self.document_revision.wrapping_add(1);
        self.refresh_assignments()?;
        Ok(())
    }

    /// Atomic single-document save for the dirty owner.
    pub fn save(&mut self) -> Result<(), DocumentError> {
        let owner = self
            .dirty_owner
            .clone()
            .ok_or_else(|| DocumentError::Semantic("nothing to save".into()))?;
        match owner {
            DirtyOwner::Root => {
                if !self.root_revision.matches_disk()? {
                    return Err(DocumentError::Conflict {
                        path: self.root_path.clone(),
                        detail: "SHA-256 changed on disk".into(),
                    });
                }
                validate_project_semantics(&self.project)?;
                atomic_write_json(&self.root_path, &self.project, validate_project_value)?;
                self.root_revision = SourceRevision::capture(&self.root_path)?;
            }
            DirtyOwner::External { level_iid } => {
                let handle = self
                    .levels
                    .iter()
                    .find(|l| l.iid == level_iid)
                    .ok_or_else(|| DocumentError::Semantic("external level missing".into()))?;
                let (path, revision) = match &handle.storage {
                    LevelStorage::External { path, revision } => (path.clone(), revision.clone()),
                    LevelStorage::Embedded => {
                        return Err(DocumentError::Semantic(
                            "external dirty owner points at embedded level".into(),
                        ));
                    }
                };
                if !revision.matches_disk()? {
                    return Err(DocumentError::Conflict {
                        path: path.clone(),
                        detail: "SHA-256 changed on disk".into(),
                    });
                }
                let doc = self
                    .external_docs
                    .get(&level_iid)
                    .ok_or_else(|| DocumentError::Semantic("external doc missing".into()))?;
                validate_external_level_semantics(doc, &level_iid)?;
                atomic_write_json(&path, doc, validate_level_value)?;
                let new_revision = SourceRevision::capture(&path)?;
                if let Some(level) = self.levels.iter_mut().find(|l| l.iid == level_iid) {
                    level.storage = LevelStorage::External {
                        path,
                        revision: new_revision,
                    };
                }
            }
        }
        self.dirty_owner = None;
        self.undo.clear();
        Ok(())
    }

    /// Absolute path of the document that owns the active level body (root or `.ldtkl`).
    pub fn external_editor_path(&self) -> PathBuf {
        match &self.active_handle().storage {
            LevelStorage::Embedded => self.root_path.clone(),
            LevelStorage::External { path, .. } => path.clone(),
        }
    }

    /// Blocks while dirty, then runs `$VISUAL` or `$EDITOR` on the owning file.
    ///
    /// After a successful editor exit, reloads the project via
    /// [`reload_after_external_edit`](Self::reload_after_external_edit).
    pub fn open_in_external_editor(&mut self) -> Result<(), DocumentError> {
        if self.is_dirty() {
            return Err(DocumentError::Semantic(
                "save or discard before opening the external editor".into(),
            ));
        }
        let path = self.external_editor_path();
        let cmd = env::var("VISUAL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| env::var("EDITOR").ok().filter(|s| !s.trim().is_empty()))
            .ok_or_else(|| {
                DocumentError::ExternalEditor("neither $VISUAL nor $EDITOR is set".into())
            })?;
        let mut parts = shell_words::split(&cmd).map_err(|err| {
            DocumentError::ExternalEditor(format!("failed to parse editor command: {err}"))
        })?;
        if parts.is_empty() {
            return Err(DocumentError::ExternalEditor(
                "editor command is empty".into(),
            ));
        }
        let program = parts.remove(0);
        let status = Command::new(&program)
            .args(&parts)
            .arg(&path)
            .status()
            .map_err(|err| {
                DocumentError::ExternalEditor(format!("failed to spawn {program}: {err}"))
            })?;
        if !status.success() {
            return Err(DocumentError::ExternalEditor(format!(
                "editor exited with {status}"
            )));
        }
        self.reload_after_external_edit()?;
        Ok(())
    }

    /// Full project reopen after an external edit, preserving session-only state.
    ///
    /// Keeps assignment config/seed, manual IntGrid mapping, and the active
    /// level iid when it still exists. Clears dirty/undo because the tree is
    /// rebuilt from disk.
    pub fn reload_after_external_edit(&mut self) -> Result<(), DocumentError> {
        // Full project reload preserving assignment seed/config.
        let config = self.assignment.config.clone();
        let seed = self.assignment.seed;
        let manual_int_grid_mapping = self.manual_int_grid_mapping.clone();
        let active_iid = self.active_handle().iid.clone();
        let mut reloaded = Self::open(&self.root_path)?;
        reloaded.assignment.config = config;
        reloaded.assignment.seed = seed;
        reloaded.manual_int_grid_mapping = manual_int_grid_mapping;
        if let Some(index) = reloaded.levels.iter().position(|l| l.iid == active_iid) {
            reloaded.active_level = index;
        }
        reloaded.refresh_assignments()?;
        *self = reloaded;
        Ok(())
    }

    /// Writes an Agent's Goal EntityRef (or clears it) as a validated document patch.
    ///
    /// `goal_iid = None` stores null when the field is nullable. Both Agent and
    /// Goal must live on the active level with session identifier roles.
    pub fn set_goal_link(
        &mut self,
        agent_iid: &str,
        goal_iid: Option<&str>,
    ) -> Result<(), DocumentError> {
        self.validate_goal_link(agent_iid, goal_iid)?;
        let field_id = self.assignment.config.goal_field_identifier.clone();
        let level = self.active_level_value()?;
        let (old_value, old_editor) = read_field_pair(level, agent_iid, &field_id)?;
        let (new_value, new_editor) = DocumentPatch::entity_ref_values(goal_iid);
        let patch = DocumentPatch::SetAgentGoalRef {
            level_pointer: self.active_handle().iid.clone(),
            agent_iid: agent_iid.to_string(),
            field_identifier: field_id,
            old_value,
            new_value,
            old_editor,
            new_editor,
        };
        self.apply(patch)
    }

    /// Moves an existing entity while retaining both LDtk position encodings.
    pub fn move_entity(
        &mut self,
        entity_iid: &str,
        new_px: (i64, i64),
        new_grid: (i64, i64),
    ) -> Result<(), DocumentError> {
        let surface = self.active_surface()?;
        let entity = surface
            .entities
            .iter()
            .find(|entity| entity.iid == entity_iid)
            .ok_or_else(|| DocumentError::Semantic(format!("entity {entity_iid} not found")))?;
        self.apply(DocumentPatch::MoveEntity {
            level_pointer: surface.level_iid,
            entity_iid: entity_iid.to_string(),
            old_px: entity.px,
            new_px,
            old_grid: entity.grid,
            new_grid,
        })
    }

    /// Patches one supported existing field and derives its matching LDtk
    /// `realEditorValues`; callers cannot create fields or edit unsupported
    /// shapes through this API.
    pub fn set_entity_field(
        &mut self,
        entity_iid: &str,
        field_identifier: &str,
        new_value: Value,
    ) -> Result<(), DocumentError> {
        let surface = self.active_surface()?;
        let entity = surface
            .entities
            .iter()
            .find(|entity| entity.iid == entity_iid)
            .ok_or_else(|| DocumentError::Semantic(format!("entity {entity_iid} not found")))?;
        let field = entity
            .fields
            .iter()
            .find(|field| field.identifier == field_identifier)
            .ok_or_else(|| {
                DocumentError::Semantic(format!(
                    "entity {entity_iid} missing field {field_identifier}"
                ))
            })?;
        let new_editor = if new_value.is_null() {
            json!([])
        } else if field.is_array {
            let points = new_value.as_array().ok_or_else(|| {
                DocumentError::Semantic("Array<Point> requires an array value".into())
            })?;
            DocumentPatch::point_array_editor_values(points).map_err(DocumentError::Semantic)?
        } else {
            DocumentPatch::scalar_editor_values(&field.type_name, &new_value)
                .map_err(DocumentError::Semantic)?
        };
        self.apply(DocumentPatch::SetEntityField {
            level_pointer: surface.level_iid,
            entity_iid: entity_iid.to_string(),
            field_identifier: field_identifier.to_string(),
            old_value: field.value.clone().unwrap_or(Value::Null),
            new_value,
            old_editor: field.real_editor_values.clone(),
            new_editor,
        })
    }

    /// Re-resolves Agent→Goal pairs on the active surface using the assignment seed.
    ///
    /// Uses a project-wide entity index so dangling, wrong-role, and cross-level
    /// EntityRefs remain distinct. Does not dirty LDtk or change the seed.
    pub fn refresh_assignments(&mut self) -> Result<(), DocumentError> {
        let surface = self.active_surface()?;
        let config = &self.assignment.config;
        let agents: Vec<EntityView> = surface
            .entities
            .iter()
            .filter(|e| e.identifier == config.agent_identifier)
            .cloned()
            .collect();
        let goals: Vec<EntityView> = surface
            .entities
            .iter()
            .filter(|e| e.identifier == config.goal_identifier)
            .cloned()
            .collect();
        let all_entities = self.all_entities()?;
        self.assignment.resolved = super::assignment::resolve_assignments_with_entities(
            &agents,
            &goals,
            &all_entities,
            config,
            self.assignment.seed,
        );
        Ok(())
    }

    /// Flattened Agent iid → Goal iid (or error string) for UI and solver wiring.
    pub fn resolved_pairs(&self) -> Vec<(String, Result<String, String>)> {
        self.assignment
            .resolved
            .iter()
            .map(|(agent, goal)| {
                let mapped = match goal {
                    ResolvedGoal::Explicit(id)
                    | ResolvedGoal::SoleGoal(id)
                    | ResolvedGoal::SeededRandom(id) => Ok(id.clone()),
                    ResolvedGoal::Invalid(err) => Err(err.to_string()),
                };
                (agent.clone(), mapped)
            })
            .collect()
    }

    fn ensure_dirty_owner_for_active(&mut self) -> Result<(), DocumentError> {
        let desired = match &self.active_handle().storage {
            LevelStorage::Embedded => DirtyOwner::Root,
            LevelStorage::External { .. } => DirtyOwner::External {
                level_iid: self.active_handle().iid.clone(),
            },
        };
        match &self.dirty_owner {
            None => {
                self.dirty_owner = Some(desired);
                Ok(())
            }
            Some(current) if current == &desired => Ok(()),
            Some(_) => Err(DocumentError::DirtySwitch),
        }
    }

    /// Sets a visible, process-local terrain override without modifying LDtk.
    pub fn set_manual_int_grid_mapping(
        &mut self,
        value: i32,
        kind: TerrainKind,
    ) -> Result<(), DocumentError> {
        if matches!(&kind, TerrainKind::Walkable { cost: 0, .. }) {
            return Err(DocumentError::Semantic(
                "walkable IntGrid mapping cost must be positive".into(),
            ));
        }
        self.manual_int_grid_mapping.insert(value, kind);
        self.document_revision = self.document_revision.wrapping_add(1);
        Ok(())
    }

    /// Removes a session-only terrain override for `value` without touching LDtk.
    ///
    /// Bumps `document_revision` only when an override was actually present.
    pub fn clear_manual_int_grid_mapping(&mut self, value: i32) {
        if self.manual_int_grid_mapping.remove(&value).is_some() {
            self.document_revision = self.document_revision.wrapping_add(1);
        }
    }

    fn validate_goal_link(
        &self,
        agent_iid: &str,
        goal_iid: Option<&str>,
    ) -> Result<(), DocumentError> {
        let surface = self.active_surface()?;
        let config = &self.assignment.config;
        let agent = surface
            .entities
            .iter()
            .find(|entity| entity.iid == agent_iid)
            .ok_or_else(|| {
                DocumentError::Semantic(format!(
                    "Agent {agent_iid} does not exist on the active level"
                ))
            })?;
        if agent.identifier != config.agent_identifier {
            return Err(DocumentError::Semantic(format!(
                "entity {agent_iid} is {}, not {}",
                agent.identifier, config.agent_identifier
            )));
        }
        let field = agent
            .fields
            .iter()
            .find(|field| field.identifier == config.goal_field_identifier)
            .ok_or_else(|| {
                DocumentError::Semantic(format!(
                    "Agent {agent_iid} has no {} field",
                    config.goal_field_identifier
                ))
            })?;
        if field.type_name != "EntityRef" || field.is_array {
            return Err(DocumentError::Semantic(format!(
                "Agent {agent_iid} {} field must be a scalar EntityRef",
                config.goal_field_identifier
            )));
        }
        if goal_iid.is_none() && !field.can_be_null {
            return Err(DocumentError::Semantic(format!(
                "Agent {agent_iid} {} field is not nullable",
                config.goal_field_identifier
            )));
        }
        if let Some(goal_iid) = goal_iid {
            let goal = surface
                .entities
                .iter()
                .find(|entity| entity.iid == goal_iid)
                .ok_or_else(|| {
                    DocumentError::Semantic(format!(
                        "Goal {goal_iid} is missing from the active level"
                    ))
                })?;
            if goal.identifier != config.goal_identifier {
                return Err(DocumentError::Semantic(format!(
                    "entity {goal_iid} is {}, not {}",
                    goal.identifier, config.goal_identifier
                )));
            }
        }
        Ok(())
    }

    fn validate_patch_for_active(&self, patch: &DocumentPatch) -> Result<(), DocumentError> {
        match patch {
            DocumentPatch::SetIntGridCell {
                layer_iid,
                index,
                old,
                new,
                ..
            } => {
                let surface = self.active_surface()?;
                if layer_iid != &surface.int_grid_layer_iid {
                    return Err(DocumentError::Semantic(format!(
                        "IntGrid layer {layer_iid} is not the active editable layer"
                    )));
                }
                if *index >= surface.int_grid_csv.len() {
                    return Err(DocumentError::Semantic(format!(
                        "intGridCsv index {index} out of range"
                    )));
                }
                if surface.int_grid_csv[*index] as i64 != *old {
                    return Err(DocumentError::Semantic(
                        "IntGrid patch no longer matches the active cell value".into(),
                    ));
                }
                let value = i32::try_from(*new).map_err(|_| {
                    DocumentError::Semantic(format!("IntGrid value {new} is outside i32 range"))
                })?;
                if surface.value_mapping.resolve(value).is_none() {
                    return Err(DocumentError::Semantic(format!(
                        "IntGrid value {value} is neither declared nor mapped for this session"
                    )));
                }
                Ok(())
            }
            DocumentPatch::MoveEntity {
                entity_iid,
                old_px,
                old_grid,
                ..
            } => {
                let surface = self.active_surface()?;
                let entity = surface
                    .entities
                    .iter()
                    .find(|entity| entity.iid == *entity_iid)
                    .ok_or_else(|| {
                        DocumentError::Semantic(format!("entity {entity_iid} not found"))
                    })?;
                if entity.px != *old_px || entity.grid != *old_grid {
                    return Err(DocumentError::Semantic(
                        "entity move patch no longer matches the authored position".into(),
                    ));
                }
                Ok(())
            }
            DocumentPatch::SetEntityField {
                entity_iid,
                field_identifier,
                old_value,
                new_value,
                old_editor,
                new_editor,
                ..
            } => {
                let surface = self.active_surface()?;
                let entity = surface
                    .entities
                    .iter()
                    .find(|entity| entity.iid == *entity_iid)
                    .ok_or_else(|| {
                        DocumentError::Semantic(format!("entity {entity_iid} not found"))
                    })?;
                let field = entity
                    .fields
                    .iter()
                    .find(|field| field.identifier == *field_identifier)
                    .ok_or_else(|| {
                        DocumentError::Semantic(format!(
                            "entity {entity_iid} missing field {field_identifier}"
                        ))
                    })?;
                let actual_value = field.value.clone().unwrap_or(Value::Null);
                if &actual_value != old_value || &field.real_editor_values != old_editor {
                    return Err(DocumentError::Semantic(
                        "field patch no longer matches the authored value".into(),
                    ));
                }
                super::patch::validate_field_write(field, new_value, new_editor)
                    .map_err(DocumentError::Semantic)
            }
            DocumentPatch::SetAgentGoalRef {
                agent_iid,
                field_identifier,
                old_value,
                new_value,
                old_editor,
                new_editor,
                ..
            } => {
                if field_identifier != &self.assignment.config.goal_field_identifier {
                    return Err(DocumentError::Semantic(
                        "Agent Goal patch targets a field outside the session mapping".into(),
                    ));
                }
                let goal = new_value.get("entityIid").and_then(|value| value.as_str());
                let (expected_value, expected_editor) = DocumentPatch::entity_ref_values(goal);
                if new_value != &expected_value || new_editor != &expected_editor {
                    return Err(DocumentError::Semantic(
                        "Agent Goal EntityRef must use compact __value and matching V_EntityRef editor values"
                            .into(),
                    ));
                }
                let level = self.active_level_value()?;
                let (actual_value, actual_editor) =
                    read_field_pair(level, agent_iid, field_identifier)?;
                if &actual_value != old_value || &actual_editor != old_editor {
                    return Err(DocumentError::Semantic(
                        "Agent Goal patch no longer matches the authored value".into(),
                    ));
                }
                self.validate_goal_link(agent_iid, goal)
            }
        }
    }

    fn all_entities(&self) -> Result<Vec<EntityView>, DocumentError> {
        let world_iid = match &self.scope {
            WorldScope::ImplicitRootLevels => None,
            WorldScope::SoleExplicitWorld { iid, .. } => Some(iid.as_str()),
        };
        let mut entities = Vec::new();
        for handle in &self.levels {
            let level = match &handle.storage {
                LevelStorage::Embedded => {
                    self.project.pointer(&handle.root_pointer).ok_or_else(|| {
                        DocumentError::Semantic("embedded level pointer missing".into())
                    })?
                }
                LevelStorage::External { .. } => self
                    .external_docs
                    .get(&handle.iid)
                    .ok_or_else(|| DocumentError::Semantic("external level doc missing".into()))?,
            };
            entities.extend(parse_entities(
                level,
                &handle.iid,
                world_iid,
                &self.project,
            )?);
        }
        Ok(entities)
    }
}

fn resolve_world_scope(project: &Value) -> Result<(WorldScope, Vec<Value>), DocumentError> {
    let worlds = project
        .get("worlds")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    match worlds.len() {
        0 => {
            let levels = project
                .get("levels")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            Ok((WorldScope::ImplicitRootLevels, levels))
        }
        1 => {
            let world = &worlds[0];
            let iid = world
                .get("iid")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let identifier = world
                .get("identifier")
                .and_then(|v| v.as_str())
                .unwrap_or("World")
                .to_string();
            let levels = world
                .get("levels")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            Ok((WorldScope::SoleExplicitWorld { iid, identifier }, levels))
        }
        count => Err(DocumentError::MultiWorld { count }),
    }
}

fn build_int_grid_mapping(
    project: &Value,
    active_layer_identifier: &str,
    manual: &BTreeMap<i32, TerrainKind>,
) -> Result<IntGridValueMapping, DocumentError> {
    let mut mapping = IntGridValueMapping {
        manual: manual.clone(),
        ..IntGridValueMapping::default()
    };
    mapping.classes.insert(
        0,
        TerrainClass {
            identifier: Some("Empty".into()),
            color: Rgb::new(30, 30, 40),
            kind: TerrainKind::Walkable { height: 0, cost: 1 },
        },
    );
    let Some(layers) = project.pointer("/defs/layers").and_then(|v| v.as_array()) else {
        return Ok(mapping);
    };
    for layer in layers {
        if layer.get("type").and_then(|v| v.as_str()) != Some("IntGrid")
            || layer.get("identifier").and_then(|v| v.as_str()) != Some(active_layer_identifier)
        {
            continue;
        }
        let Some(values) = layer.get("intGridValues").and_then(|v| v.as_array()) else {
            continue;
        };
        let mut seen = BTreeSet::new();
        for def in values {
            let Some(value) = def.get("value").and_then(|v| v.as_i64()).map(|v| v as i32) else {
                return Err(DocumentError::Semantic(
                    "IntGrid value definition is missing an i32 value".into(),
                ));
            };
            if !seen.insert(value) {
                return Err(DocumentError::Semantic(format!(
                    "IntGrid layer {active_layer_identifier} defines numeric value {value} more than once"
                )));
            }
            let identifier = def
                .get("identifier")
                .and_then(|v| v.as_str())
                .map(str::to_string);
            let color = def
                .get("color")
                .and_then(|v| v.as_str())
                .and_then(Rgb::parse_hex)
                .unwrap_or(Rgb::new(80, 80, 80));
            // Keep color for heat. Semantic kind still comes from resolve()
            // (auto identifiers, manual, or value-as-cost); placeholder here is
            // only for callers that read TerrainClass.kind directly.
            let kind = auto_terrain_kind(identifier.as_deref()).unwrap_or(TerrainKind::Blocked);
            mapping.classes.insert(
                value,
                TerrainClass {
                    identifier,
                    color,
                    kind,
                },
            );
        }
        return Ok(mapping);
    }
    Ok(mapping)
}

fn auto_terrain_kind(identifier: Option<&str>) -> Option<TerrainKind> {
    let id = identifier?;
    if id == "Blocked" {
        return Some(TerrainKind::Blocked);
    }
    if id == "Walkable" {
        return Some(TerrainKind::Walkable { height: 0, cost: 1 });
    }
    if let Some(rest) = id.strip_prefix("Walkable_H") {
        let (h, c) = rest.split_once("_C")?;
        if h.is_empty()
            || c.is_empty()
            || !h.bytes().all(|byte| byte.is_ascii_digit())
            || !c.bytes().all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        let height: u32 = h.parse().ok()?;
        let cost: u32 = c.parse().ok()?;
        if cost == 0 {
            return None;
        }
        return Some(TerrainKind::Walkable { height, cost });
    }
    None
}

fn build_active_surface(
    project: &Value,
    level: &Value,
    handle: &LevelHandle,
    manual_mapping: &BTreeMap<i32, TerrainKind>,
    world_iid: Option<&str>,
) -> Result<ActiveSurface, DocumentError> {
    let px_wid = level.get("pxWid").and_then(|v| v.as_i64()).unwrap_or(0);
    let px_hei = level.get("pxHei").and_then(|v| v.as_i64()).unwrap_or(0);
    let bg_color = level
        .get("__bgColor")
        .and_then(|v| v.as_str())
        .and_then(Rgb::parse_hex)
        .or_else(|| {
            level
                .get("bgColor")
                .and_then(|v| v.as_str())
                .and_then(Rgb::parse_hex)
        })
        .unwrap_or(Rgb::new(40, 40, 50));

    let default_grid_size = project
        .get("defaultGridSize")
        .and_then(|v| v.as_i64())
        .filter(|n| *n > 0)
        .unwrap_or(16);

    let layers = level
        .get("layerInstances")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut int_grid_layer = None;
    for layer in &layers {
        if layer.get("__type").and_then(|v| v.as_str()) == Some("IntGrid") {
            int_grid_layer = Some(layer);
            break;
        }
    }

    let (
        has_authored_int_grid,
        int_grid_layer_iid,
        grid_size,
        grid_width,
        grid_height,
        layer_offset,
        int_grid_csv,
        mut mapping,
        present_values,
    ) = if let Some(layer) = int_grid_layer {
        let int_grid_layer_iid = layer
            .get("iid")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let int_grid_layer_identifier = layer
            .get("__identifier")
            .and_then(|v| v.as_str())
            .ok_or_else(|| DocumentError::Semantic("IntGrid layer missing __identifier".into()))?;
        let mapping = build_int_grid_mapping(project, int_grid_layer_identifier, manual_mapping)?;
        let grid_size = layer
            .get("__gridSize")
            .and_then(|v| v.as_i64())
            .unwrap_or(default_grid_size);
        let grid_width = layer.get("__cWid").and_then(|v| v.as_i64()).unwrap_or(0);
        let grid_height = layer.get("__cHei").and_then(|v| v.as_i64()).unwrap_or(0);
        let layer_offset = (
            layer
                .get("__pxTotalOffsetX")
                .and_then(|v| v.as_i64())
                .unwrap_or(0),
            layer
                .get("__pxTotalOffsetY")
                .and_then(|v| v.as_i64())
                .unwrap_or(0),
        );
        let int_grid_csv: Vec<i32> = layer
            .get("intGridCsv")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_i64().map(|n| n as i32))
                    .collect()
            })
            .unwrap_or_default();
        let mut present_values = BTreeSet::new();
        for v in &int_grid_csv {
            present_values.insert(*v);
        }
        (
            true,
            int_grid_layer_iid,
            grid_size,
            grid_width,
            grid_height,
            layer_offset,
            int_grid_csv,
            mapping,
            present_values,
        )
    } else {
        // Continuous-only level: size a blank canvas from level pixels. This is
        // display geometry only — not an authored IntGrid for projection.
        let grid_size = default_grid_size;
        let grid_width = if grid_size > 0 {
            (px_wid + grid_size - 1) / grid_size
        } else {
            0
        };
        let grid_height = if grid_size > 0 {
            (px_hei + grid_size - 1) / grid_size
        } else {
            0
        };
        (
            false,
            String::new(),
            grid_size,
            grid_width,
            grid_height,
            (0, 0),
            Vec::new(),
            IntGridValueMapping {
                classes: BTreeMap::new(),
                manual: BTreeMap::new(),
            },
            BTreeSet::new(),
        )
    };

    if let Some(class) = mapping.classes.get_mut(&0) {
        class.color = bg_color;
    }

    let entities = parse_entities(level, &handle.iid, world_iid, project)?;
    let (contract, meta, diagnostics) = parse_level_contract_and_meta(level);

    Ok(ActiveSurface {
        level_iid: handle.iid.clone(),
        level_identifier: handle.identifier.clone(),
        px_wid,
        px_hei,
        bg_color,
        has_authored_int_grid,
        grid_size,
        grid_width,
        grid_height,
        layer_offset,
        int_grid_layer_iid,
        int_grid_csv,
        value_mapping: mapping,
        entities,
        present_values,
        contract,
        meta,
        diagnostics,
    })
}

/// Parse hard LevelContract + soft LevelMeta from LDtk level fieldInstances.
fn parse_level_contract_and_meta(
    level: &Value,
) -> (
    Option<crate::corpus::LevelContract>,
    Option<crate::corpus::LevelMeta>,
    Vec<String>,
) {
    use crate::corpus::{
        CORPUS_SCHEMA_VERSION, HarnessKind, LevelContract, LevelMeta, PrimaryFamily,
    };

    let fields = level
        .get("fieldInstances")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut by_id: BTreeMap<String, Value> = BTreeMap::new();
    for field in fields {
        if let Some(id) = field.get("__identifier").and_then(|v| v.as_str())
            && let Some(val) = field.get("__value")
        {
            by_id.insert(id.to_string(), val.clone());
        }
    }

    let mut diagnostics = Vec::new();
    let schema_version = by_id
        .get("CorpusSchemaVersion")
        .and_then(|v| v.as_i64())
        .map(|n| n as i32);

    let contract = if let Some(version) = schema_version {
        if version != CORPUS_SCHEMA_VERSION {
            diagnostics.push(format!(
                "unsupported CorpusSchemaVersion {version}; Path Lab supports {CORPUS_SCHEMA_VERSION}"
            ));
            None
        } else {
            let projection_kind = by_id
                .get("ProjectionKind")
                .and_then(|v| v.as_str())
                .and_then(parse_projection_kind_field);
            let execution_mode = by_id
                .get("ExecutionMode")
                .and_then(|v| v.as_str())
                .and_then(parse_execution_mode_field);
            let endpoint_space = by_id
                .get("EndpointSpace")
                .and_then(|v| v.as_str())
                .and_then(parse_endpoint_space_field);

            match (projection_kind, execution_mode, endpoint_space) {
                (Some(projection_kind), Some(execution_mode), Some(endpoint_space)) => {
                    Some(LevelContract {
                        corpus_schema_version: version,
                        projection_kind,
                        execution_mode,
                        endpoint_space,
                        source_units_per_pixel: by_id
                            .get("SourceUnitsPerPixel")
                            .and_then(|v| v.as_f64()),
                        source_origin_x: by_id.get("SourceOriginX").and_then(|v| v.as_f64()),
                        source_origin_y: by_id.get("SourceOriginY").and_then(|v| v.as_f64()),
                    })
                }
                _ => {
                    diagnostics.push(
                        "generated level missing ProjectionKind, ExecutionMode, or EndpointSpace"
                            .into(),
                    );
                    None
                }
            }
        }
    } else {
        None
    };

    let has_any_meta = [
        "PackId",
        "HarnessKind",
        "PrimaryFamily",
        "RecommendedSolver",
        "Notes",
    ]
    .iter()
    .any(|k| by_id.contains_key(*k));

    let meta = if has_any_meta || contract.is_some() {
        let pack_id = by_id
            .get("PackId")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let harness_kind = by_id
            .get("HarnessKind")
            .and_then(|v| v.as_str())
            .and_then(parse_harness_kind_field)
            .unwrap_or(HarnessKind::Scenario);
        let primary_family = by_id
            .get("PrimaryFamily")
            .and_then(|v| v.as_str())
            .and_then(parse_primary_family_field)
            .unwrap_or(PrimaryFamily::Grid);
        let recommended_solver = by_id
            .get("RecommendedSolver")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let notes = by_id
            .get("Notes")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        Some(LevelMeta {
            pack_id,
            harness_kind,
            primary_family,
            recommended_solver,
            notes,
        })
    } else {
        None
    };

    (contract, meta, diagnostics)
}

fn parse_projection_kind_field(s: &str) -> Option<crate::corpus::ProjectedGeometryKind> {
    use crate::corpus::ProjectedGeometryKind::*;
    match s {
        "Grid" => Some(Grid),
        "Polygon" => Some(Polygon),
        "Navmesh" => Some(Navmesh),
        _ => None,
    }
}

fn parse_execution_mode_field(s: &str) -> Option<crate::corpus::ExecutionMode> {
    use crate::corpus::ExecutionMode::*;
    match s {
        "IndependentQueries" => Some(IndependentQueries),
        "SharedGoalBatch" => Some(SharedGoalBatch),
        "JointMapf" => Some(JointMapf),
        _ => None,
    }
}

fn parse_endpoint_space_field(s: &str) -> Option<crate::corpus::EndpointSpace> {
    use crate::corpus::EndpointSpace::*;
    match s {
        "Cell" => Some(Cell),
        "GridContinuous" => Some(GridContinuous),
        "SourceUnits" => Some(SourceUnits),
        _ => None,
    }
}

fn parse_harness_kind_field(s: &str) -> Option<crate::corpus::HarnessKind> {
    use crate::corpus::HarnessKind::*;
    match s {
        "Map" => Some(Map),
        "Scenario" => Some(Scenario),
        "Fixture" => Some(Fixture),
        "Scene" => Some(Scene),
        "TraceInitial" => Some(TraceInitial),
        _ => None,
    }
}

fn parse_primary_family_field(s: &str) -> Option<crate::corpus::PrimaryFamily> {
    use crate::corpus::PrimaryFamily::*;
    match s {
        "grid" | "Grid" => Some(Grid),
        "any-angle" | "AnyAngle" => Some(AnyAngle),
        "polygon" | "Polygon" => Some(Polygon),
        "navmesh" | "Navmesh" => Some(Navmesh),
        "mapf" | "Mapf" => Some(Mapf),
        "replanning" | "Replanning" => Some(Replanning),
        _ => None,
    }
}

fn parse_entities(
    level: &Value,
    level_iid: &str,
    world_iid: Option<&str>,
    project: &Value,
) -> Result<Vec<EntityView>, DocumentError> {
    let mut entities = Vec::new();
    let layers = level
        .get("layerInstances")
        .and_then(|value| value.as_array())
        .ok_or_else(|| DocumentError::Semantic("level missing layerInstances".into()))?;
    for layer in layers {
        if layer.get("__type").and_then(|value| value.as_str()) != Some("Entities") {
            continue;
        }
        let Some(instances) = layer
            .get("entityInstances")
            .and_then(|value| value.as_array())
        else {
            continue;
        };
        for entity in instances {
            entities.push(parse_entity(entity, level_iid, world_iid, project)?);
        }
    }
    Ok(entities)
}

fn parse_entity(
    entity: &Value,
    level_iid: &str,
    world_iid: Option<&str>,
    project: &Value,
) -> Result<EntityView, DocumentError> {
    let iid = entity
        .get("iid")
        .and_then(|v| v.as_str())
        .ok_or_else(|| DocumentError::Semantic("entity missing iid".into()))?
        .to_string();
    let identifier = entity
        .get("__identifier")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let px = (
        entity
            .pointer("/px/0")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        entity
            .pointer("/px/1")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
    );
    let grid = (
        entity
            .pointer("/__grid/0")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        entity
            .pointer("/__grid/1")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
    );
    let pivot = (
        entity
            .pointer("/__pivot/0")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.5),
        entity
            .pointer("/__pivot/1")
            .and_then(|v| v.as_f64())
            .unwrap_or(1.0),
    );
    let width = entity.get("width").and_then(|v| v.as_i64()).unwrap_or(0);
    let height = entity.get("height").and_then(|v| v.as_i64()).unwrap_or(0);
    let mut fields = Vec::new();
    if let Some(arr) = entity.get("fieldInstances").and_then(|v| v.as_array()) {
        for field in arr {
            let type_name = field
                .get("__type")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let is_array = type_name.starts_with("Array<");
            let bare = type_name
                .strip_prefix("Array<")
                .and_then(|s| s.strip_suffix('>'))
                .unwrap_or(type_name.as_str())
                .to_string();
            let field_identifier = field
                .get("__identifier")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let def_uid = field.get("defUid").and_then(|v| v.as_i64()).unwrap_or(0);
            let metadata = field_metadata(project, &identifier, &field_identifier, def_uid);
            fields.push(FieldView {
                identifier: field_identifier,
                type_name: if is_array {
                    format!("Array<{bare}>")
                } else {
                    bare.clone()
                },
                def_uid,
                can_be_null: metadata.can_be_null,
                is_array,
                array_min_length: metadata.array_min_length,
                array_max_length: metadata.array_max_length,
                value: field.get("__value").cloned(),
                real_editor_values: field
                    .get("realEditorValues")
                    .cloned()
                    .unwrap_or_else(|| json!([])),
            });
        }
    }
    Ok(EntityView {
        iid,
        identifier,
        level_iid: level_iid.to_string(),
        world_iid: world_iid.map(str::to_string),
        px,
        grid,
        pivot,
        width,
        height,
        fields,
    })
}

#[derive(Default)]
struct FieldMetadata {
    can_be_null: bool,
    array_min_length: Option<usize>,
    array_max_length: Option<usize>,
}

fn field_metadata(
    project: &Value,
    entity_identifier: &str,
    field_identifier: &str,
    def_uid: i64,
) -> FieldMetadata {
    let Some(entities) = project
        .pointer("/defs/entities")
        .and_then(|value| value.as_array())
    else {
        return FieldMetadata::default();
    };
    let Some(entity) = entities.iter().find(|entity| {
        entity.get("identifier").and_then(|value| value.as_str()) == Some(entity_identifier)
    }) else {
        return FieldMetadata::default();
    };
    let Some(field) = entity
        .get("fieldDefs")
        .and_then(|value| value.as_array())
        .and_then(|fields| {
            fields.iter().find(|field| {
                field.get("uid").and_then(|value| value.as_i64()) == Some(def_uid)
                    || field.get("identifier").and_then(|value| value.as_str())
                        == Some(field_identifier)
            })
        })
    else {
        return FieldMetadata::default();
    };
    FieldMetadata {
        can_be_null: field
            .get("canBeNull")
            .and_then(|value| value.as_bool())
            .unwrap_or(false),
        array_min_length: field
            .get("arrayMinLength")
            .and_then(|value| value.as_u64())
            .map(|value| value as usize),
        array_max_length: field
            .get("arrayMaxLength")
            .and_then(|value| value.as_u64())
            .map(|value| value as usize),
    }
}

fn read_field_pair(
    level: &Value,
    entity_iid: &str,
    field_identifier: &str,
) -> Result<(Value, Value), DocumentError> {
    let layers = level
        .get("layerInstances")
        .and_then(|v| v.as_array())
        .ok_or_else(|| DocumentError::Semantic("missing layerInstances".into()))?;
    for layer in layers {
        if layer.get("__type").and_then(|v| v.as_str()) != Some("Entities") {
            continue;
        }
        let Some(entities) = layer.get("entityInstances").and_then(|v| v.as_array()) else {
            continue;
        };
        for entity in entities {
            if entity.get("iid").and_then(|v| v.as_str()) != Some(entity_iid) {
                continue;
            }
            let Some(fields) = entity.get("fieldInstances").and_then(|v| v.as_array()) else {
                continue;
            };
            for field in fields {
                if field.get("__identifier").and_then(|v| v.as_str()) == Some(field_identifier) {
                    return Ok((
                        field.get("__value").cloned().unwrap_or(Value::Null),
                        field
                            .get("realEditorValues")
                            .cloned()
                            .unwrap_or_else(|| json!([])),
                    ));
                }
            }
        }
    }
    Err(DocumentError::Semantic(format!(
        "field {field_identifier} on {entity_iid} not found"
    )))
}

static NEXT_TEMP_FILE: AtomicU64 = AtomicU64::new(0);

fn atomic_write_json(
    path: &Path,
    value: &Value,
    validate: fn(&Value) -> Result<(), DocumentError>,
) -> Result<(), DocumentError> {
    // Validate the in-memory owner before creating any staged file.  The staged
    // bytes are validated again below, before rename.
    validate(value)?;
    let parent = path.parent().unwrap_or(Path::new("."));
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| DocumentError::Semantic("path missing file name".into()))?;
    let temp_name = format!(
        ".{file_name}.condor-path-lab-{}-{}.tmp",
        std::process::id(),
        NEXT_TEMP_FILE.fetch_add(1, Ordering::Relaxed)
    );
    let temp_path = parent.join(temp_name);

    let bytes = serde_json::to_vec_pretty(value).map_err(|source| DocumentError::Json {
        path: path.to_path_buf(),
        source,
    })?;

    // Preserve permissions when source exists.
    let perms = fs::metadata(path).ok().map(|m| m.permissions());

    let write_result = (|| -> Result<(), DocumentError> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
            .map_err(|source| DocumentError::Io {
                path: temp_path.clone(),
                source,
            })?;
        file.write_all(&bytes).map_err(|source| DocumentError::Io {
            path: temp_path.clone(),
            source,
        })?;
        file.flush().map_err(|source| DocumentError::Io {
            path: temp_path.clone(),
            source,
        })?;
        file.sync_all().map_err(|source| DocumentError::Io {
            path: temp_path.clone(),
            source,
        })?;
        drop(file);
        if let Some(perms) = perms {
            fs::set_permissions(&temp_path, perms).map_err(|source| DocumentError::Io {
                path: temp_path.clone(),
                source,
            })?;
        }
        let staged = fs::read(&temp_path).map_err(|source| DocumentError::Io {
            path: temp_path.clone(),
            source,
        })?;
        let parsed: Value =
            serde_json::from_slice(&staged).map_err(|source| DocumentError::Json {
                path: temp_path.clone(),
                source,
            })?;
        validate(&parsed)?;
        if hash_bytes(&staged) != hash_bytes(&bytes) {
            return Err(DocumentError::Semantic("staged bytes hash mismatch".into()));
        }
        fs::rename(&temp_path, path).map_err(|source| DocumentError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        File::open(parent)
            .and_then(|dir| dir.sync_all())
            .map_err(|source| DocumentError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        Ok(())
    })();

    if let Err(error) = write_result {
        let _ = fs::remove_file(&temp_path);
        return Err(error);
    }
    Ok(())
}

fn validate_project_semantics(project: &Value) -> Result<(), DocumentError> {
    let version = project
        .get("jsonVersion")
        .and_then(|value| value.as_str())
        .unwrap_or("");
    if version != "1.5.3" {
        return Err(DocumentError::Version {
            found: version.to_string(),
        });
    }
    let (_, levels) = resolve_world_scope(project)?;
    let mut iids = BTreeSet::new();
    for level in levels {
        let iid = level
            .get("iid")
            .and_then(|value| value.as_str())
            .ok_or_else(|| DocumentError::Semantic("level missing iid".into()))?
            .to_string();
        if !iids.insert(iid.clone()) {
            return Err(DocumentError::Semantic(format!(
                "duplicate level iid {iid}"
            )));
        }
    }
    Ok(())
}

fn validate_external_level_semantics(
    level: &Value,
    expected_iid: &str,
) -> Result<(), DocumentError> {
    let iid = level
        .get("iid")
        .and_then(|value| value.as_str())
        .ok_or_else(|| DocumentError::Semantic("external level missing iid".into()))?;
    if iid != expected_iid {
        return Err(DocumentError::Semantic(format!(
            "external level iid {iid} does not match root header {expected_iid}"
        )));
    }
    Ok(())
}

fn random_seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0xc0ad_0b51)
        ^ (std::process::id() as u64).wrapping_mul(0x9E37_79B9)
}

impl ActiveSurface {
    /// Resolves one IntGrid cell value through the session terrain mapping.
    pub fn terrain(&self, value: i32) -> Option<TerrainKind> {
        self.value_mapping.resolve(value)
    }

    /// True when every value present in `int_grid_csv` has a terrain mapping.
    pub fn mapping_complete(&self) -> Result<(), String> {
        if !self.has_authored_int_grid {
            return Err("level has no authored IntGrid layer".into());
        }
        self.value_mapping.is_complete_for(&self.present_values)
    }

    /// Entities on this surface whose identifier matches the session Agent role.
    pub fn agents(&self, config: &AssignmentConfig) -> Vec<&EntityView> {
        self.entities
            .iter()
            .filter(|e| e.identifier == config.agent_identifier)
            .collect()
    }

    /// Entities on this surface whose identifier matches the session Goal role.
    pub fn goals(&self, config: &AssignmentConfig) -> Vec<&EntityView> {
        self.entities
            .iter()
            .filter(|e| e.identifier == config.goal_identifier)
            .collect()
    }

    /// True when a generated contract is present but invalid/unsupported.
    pub fn has_contract_error(&self) -> bool {
        !self.diagnostics.is_empty()
            && self
                .diagnostics
                .iter()
                .any(|d| d.contains("CorpusSchemaVersion") || d.contains("generated level"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::{EndpointSpace, ExecutionMode, ProjectedGeometryKind};

    #[test]
    fn fixture_levels_have_authored_int_grid_and_no_contract() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/world.ldtk");
        let world = WorldSession::open(path).expect("open");
        let surface = world.active_surface().expect("surface");
        assert!(surface.has_authored_int_grid);
        assert!(surface.contract.is_none());
        assert!(surface.meta.is_none());
        assert!(surface.diagnostics.is_empty());
    }

    #[test]
    fn generated_contract_fields_parse_from_field_instances() {
        let level = json!({
            "fieldInstances": [
                {
                    "__identifier": "CorpusSchemaVersion",
                    "__type": "Int",
                    "__value": 1
                },
                {
                    "__identifier": "ProjectionKind",
                    "__type": "LocalEnum.ProjectionKind",
                    "__value": "Grid"
                },
                {
                    "__identifier": "ExecutionMode",
                    "__type": "LocalEnum.ExecutionMode",
                    "__value": "IndependentQueries"
                },
                {
                    "__identifier": "EndpointSpace",
                    "__type": "LocalEnum.EndpointSpace",
                    "__value": "Cell"
                },
                {
                    "__identifier": "PackId",
                    "__type": "String",
                    "__value": "scenario-pack-v0-alpha"
                },
                {
                    "__identifier": "PrimaryFamily",
                    "__type": "LocalEnum.PrimaryFamily",
                    "__value": "grid"
                }
            ]
        });
        let (contract, meta, diagnostics) = parse_level_contract_and_meta(&level);
        assert!(diagnostics.is_empty());
        let contract = contract.expect("contract");
        assert_eq!(contract.corpus_schema_version, 1);
        assert_eq!(contract.projection_kind, ProjectedGeometryKind::Grid);
        assert_eq!(contract.execution_mode, ExecutionMode::IndependentQueries);
        assert_eq!(contract.endpoint_space, EndpointSpace::Cell);
        let meta = meta.expect("meta");
        assert_eq!(meta.pack_id, "scenario-pack-v0-alpha");
    }

    #[test]
    fn value_as_cost_maps_unregistered_positive_intgrid_cells() {
        // Weighted corpus packs stamp cost into the cell value without always
        // registering Walkable_H*_C* defs — resolve must still project.
        let mapping = IntGridValueMapping::default();
        assert_eq!(
            mapping.resolve(0),
            Some(TerrainKind::Walkable { height: 0, cost: 1 })
        );
        assert_eq!(
            mapping.resolve(4),
            Some(TerrainKind::Walkable { height: 0, cost: 4 })
        );
        assert_eq!(
            mapping.resolve(7),
            Some(TerrainKind::Walkable { height: 0, cost: 7 })
        );
        assert_eq!(mapping.resolve(-1), None);

        let mut with_blocked = IntGridValueMapping::default();
        with_blocked.classes.insert(
            1,
            TerrainClass {
                identifier: Some("Blocked".into()),
                color: Rgb::new(0, 0, 0),
                kind: TerrainKind::Blocked,
            },
        );
        assert_eq!(with_blocked.resolve(1), Some(TerrainKind::Blocked));
        // Def present but no auto identifier → still value-as-cost.
        with_blocked.classes.insert(
            9,
            TerrainClass {
                identifier: Some("RidgeBand".into()),
                color: Rgb::new(1, 2, 3),
                kind: TerrainKind::Blocked,
            },
        );
        assert_eq!(
            with_blocked.resolve(9),
            Some(TerrainKind::Walkable { height: 0, cost: 9 })
        );
        // Manual still wins over value-as-cost.
        with_blocked
            .manual
            .insert(9, TerrainKind::Walkable { height: 2, cost: 3 });
        assert_eq!(
            with_blocked.resolve(9),
            Some(TerrainKind::Walkable { height: 2, cost: 3 })
        );
    }

    #[test]
    fn unsupported_corpus_schema_version_is_diagnostic() {
        let level = json!({
            "fieldInstances": [
                {
                    "__identifier": "CorpusSchemaVersion",
                    "__type": "Int",
                    "__value": 99
                }
            ]
        });
        let (contract, _meta, diagnostics) = parse_level_contract_and_meta(&level);
        assert!(contract.is_none());
        assert!(
            diagnostics
                .iter()
                .any(|d| d.contains("unsupported CorpusSchemaVersion"))
        );
    }
}
