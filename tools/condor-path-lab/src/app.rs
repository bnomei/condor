//! Application state: modes, workspace, solver session, and playback.
//!
//! Owns the Path Lab mode machine ([`Mode`]), transient TUI workspace (cursor,
//! selection, edit buffers), and glue that applies colon commands, patches the
//! LDtk document, and re-runs the active planar solver. Durable authored data
//! stays in [`crate::document`]; returned routes live in [`crate::playback`].

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use crate::command::{Command, parse_command};
use crate::document::{
    AssignmentConfig, DocumentError, DocumentPatch, TerrainKind, WorldSession,
    reroll_assignment_seed,
};
use crate::playback::{PlaybackState, TurnClock};
use crate::solver::{
    SolverSession, all_descriptors, descriptor_compatibility_with_case,
    ensure_legal_case_selection, run_solver_in_session,
};

/// Path Lab interaction mode: routes keys and status chrome across browse,
/// Edit mode authoring, Run mode playback, colon commands, help, and solver pick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Browse the active LDtk level without mutating authored data.
    Normal,
    /// Author IntGrid cells, entities, fields, and session terrain mappings.
    Edit,
    /// Playback and step returned solver routes on the canvas.
    Run,
    /// Colon-command entry (`:w`, `:reroll-goals`, …).
    Command,
    /// Overlay help text; does not mutate the document.
    Help,
    /// Cycle among planar solvers for the active projection.
    Picker,
}

/// Transient TUI workspace: mode, cursor, selection, edit buffers, and status.
///
/// Survives only for the process lifetime; never written into LDtk or sidecars.
#[derive(Debug, Clone)]
pub struct WorkspaceState {
    /// Current interaction mode (routes keys and chrome).
    pub mode: Mode,
    /// Cell under the editing cursor.
    pub cursor: (i64, i64),
    /// Top-left cell of the canvas viewport (camera).
    pub camera: (i64, i64),
    /// Selected entity iid when focusing Agent/Obstacle/Nav* entities.
    pub selected_entity: Option<String>,
    /// Status-line message for the current operation.
    pub status: String,
    /// Colon-command entry buffer (Mode::Command).
    pub command_buffer: String,
    /// When true, IntGrid cells show numeric values over glyphs.
    pub show_numeric_overlay: bool,
    /// Per-cell authored value to restore after an `x` block toggle.
    pub prior_walkable: BTreeMap<(String, usize), i32>,
    /// Index into the selected entity's supported scalar fields.
    pub selected_field: usize,
    /// Present only while an Edit-mode field value is being typed.
    pub field_edit_buffer: Option<String>,
    /// Selected point inside an `Array<Point>` field.
    pub selected_point: usize,
    /// Point-array item currently being edited through `field_edit_buffer`.
    pub editing_point: Option<usize>,
    /// Present only while an Edit-mode manual IntGrid mapping is being typed.
    pub mapping_edit_buffer: Option<String>,
}

impl Default for WorkspaceState {
    fn default() -> Self {
        Self {
            mode: Mode::Normal,
            cursor: (0, 0),
            camera: (0, 0),
            selected_entity: None,
            status: "ready".into(),
            command_buffer: String::new(),
            show_numeric_overlay: false,
            prior_walkable: BTreeMap::new(),
            selected_field: 0,
            field_edit_buffer: None,
            selected_point: 0,
            editing_point: None,
            mapping_edit_buffer: None,
        }
    }
}

/// Mutable Path Lab session: LDtk world, workspace chrome, solver session, and
/// playback.
#[derive(Debug)]
pub struct App {
    /// Open LDtk world session (project + active level).
    pub world: WorldSession,
    /// Transient TUI chrome and edit buffers.
    pub workspace: WorkspaceState,
    /// Selected solver, settings, and last run report.
    pub solver: SolverSession,
    /// Route playback clock and timeline.
    pub playback: PlaybackState,
    /// Consumed by the terminal owner so it can suspend raw/alternate mode first.
    pub external_editor_requested: bool,
}

impl App {
    /// Loads an LDtk project into a fresh session with default workspace,
    /// solver, and playback.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DocumentError> {
        let world = WorldSession::open(path)?;
        let mut app = Self {
            world,
            workspace: WorkspaceState::default(),
            solver: SolverSession::default(),
            playback: PlaybackState::default(),
            external_editor_requested: false,
        };
        app.workspace.status = format!(
            "loaded {} · {} levels",
            app.world.root_path.display(),
            app.world.levels.len()
        );
        Ok(app)
    }

    /// Status-bar title: project · level · dirty · solver · mode · playback
    /// speed.
    pub fn title_line(&self) -> String {
        let handle = self.world.active_handle();
        let dirty = if self.world.is_dirty() { " [+]" } else { "" };
        let mode = match self.workspace.mode {
            Mode::Normal => "NORMAL",
            Mode::Edit => "EDIT",
            Mode::Run => {
                if self.playback.clock == TurnClock::Playing {
                    "PLAY"
                } else {
                    "RUN"
                }
            }
            Mode::Command => "COMMAND",
            Mode::Help => "HELP",
            Mode::Picker => "SOLVER",
        };
        let solver = self.solver.descriptor().title;
        format!(
            "{} / {}{dirty} · {solver} · {mode} {:.1}×",
            self.world
                .root_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("project"),
            handle.identifier,
            self.playback.speed
        )
    }

    /// Enters Edit mode for IntGrid painting, entity fields, and mapping
    /// overrides.
    pub fn enter_edit(&mut self) {
        self.workspace.mode = Mode::Edit;
        self.workspace.status =
            "edit: +/− cycle walkable · x toggle blocked · u/U undo/redo".into();
    }

    /// Returns to Normal mode and clears command / field / mapping edit
    /// buffers.
    pub fn enter_normal(&mut self) {
        self.workspace.mode = Mode::Normal;
        self.workspace.command_buffer.clear();
        self.workspace.field_edit_buffer = None;
        self.workspace.editing_point = None;
        self.workspace.mapping_edit_buffer = None;
    }

    /// Enters Run mode for playback of the current solver session timeline.
    pub fn enter_run(&mut self) {
        self.workspace.mode = Mode::Run;
        self.workspace.status =
            "run: Space play/pause · ,/. step · 0/$ jump · [/] speed · r reset · R resolve".into();
    }

    /// Opens colon-command entry with an empty buffer.
    pub fn open_command(&mut self) {
        self.workspace.mode = Mode::Command;
        self.workspace.command_buffer.clear();
    }

    /// Opens the solver picker for the active projection.
    ///
    /// Every registry entry is selectable; compatibility is shown via chrome
    /// (green/red solver name, status-line reason) rather than filtering.
    pub fn open_picker(&mut self) {
        self.workspace.mode = Mode::Picker;
        self.workspace.status = match self.selected_solver_disabled_reason() {
            Some(reason) => format!(
                "solver {}/{}: {} · disabled: {reason}",
                self.solver.selected + 1,
                all_descriptors().len(),
                self.solver.descriptor().id
            ),
            None => format!(
                "solver {}/{}: {}",
                self.solver.selected + 1,
                all_descriptors().len(),
                self.solver.descriptor().id
            ),
        };
    }

    /// Moves the grid cursor within the active level bounds (no-op without a
    /// surface).
    pub fn move_cursor(&mut self, dx: i64, dy: i64) {
        if let Ok(surface) = self.world.active_surface() {
            self.workspace.cursor.0 =
                (self.workspace.cursor.0 + dx).clamp(0, surface.grid_width.saturating_sub(1));
            self.workspace.cursor.1 =
                (self.workspace.cursor.1 + dy).clamp(0, surface.grid_height.saturating_sub(1));
        }
    }

    /// Pans the canvas camera (top-left cell) within the active level bounds.
    pub fn pan_camera(&mut self, dx: i64, dy: i64) {
        if let Ok(surface) = self.world.active_surface() {
            let max_x = surface.grid_width.saturating_sub(1);
            let max_y = surface.grid_height.saturating_sub(1);
            self.workspace.camera.0 = (self.workspace.camera.0 + dx).clamp(0, max_x);
            self.workspace.camera.1 = (self.workspace.camera.1 + dy).clamp(0, max_y);
            self.workspace.status = format!(
                "camera ({}, {})",
                self.workspace.camera.0, self.workspace.camera.1
            );
        }
    }

    /// Resets camera to the level origin (used on level switch).
    pub fn reset_camera(&mut self) {
        self.workspace.camera = (0, 0);
    }

    /// Advances to the next LDtk level and invalidates solver/playback
    /// results.
    pub fn next_level(&mut self) {
        let next = (self.world.active_level + 1) % self.world.levels.len();
        match self.world.select_level(next) {
            Ok(()) => {
                self.reset_camera();
                if let Ok(surface) = self.world.active_surface() {
                    self.sync_case_selection(&surface);
                }
                self.invalidate_results();
                self.workspace.status = format!("level {}", self.world.active_handle().identifier);
            }
            Err(err) => self.workspace.status = err.to_string(),
        }
    }

    /// Steps to the previous LDtk level and invalidates solver/playback
    /// results.
    pub fn prev_level(&mut self) {
        let n = self.world.levels.len();
        let prev = (self.world.active_level + n - 1) % n;
        match self.world.select_level(prev) {
            Ok(()) => {
                self.reset_camera();
                if let Ok(surface) = self.world.active_surface() {
                    self.sync_case_selection(&surface);
                }
                self.invalidate_results();
                self.workspace.status = format!("level {}", self.world.active_handle().identifier);
            }
            Err(err) => self.workspace.status = err.to_string(),
        }
    }

    /// Drops the last solver report and clears playback after authored or
    /// session input changes.
    pub fn invalidate_results(&mut self) {
        self.solver.last_report = None;
        self.playback.clear();
    }

    /// Sync session case selection to a legal value for the active surface.
    fn sync_case_selection(&mut self, surface: &crate::document::ActiveSurface) {
        ensure_legal_case_selection(
            surface,
            &self.world.assignment.config.agent_identifier,
            &mut self.solver.case_selection,
        );
    }

    /// Runs the selected planar solver, loads the route timeline, and enters
    /// Run mode.
    ///
    /// Refuses incompatible descriptors (projection / identifier remaps)
    /// without mutating playback.
    pub fn run_selected_solver(&mut self) {
        let surface = match self.world.active_surface() {
            Ok(s) => s,
            Err(err) => {
                self.workspace.status = err.to_string();
                return;
            }
        };
        self.sync_case_selection(&surface);
        let desc = self.solver.descriptor().clone();
        if let Err(reason) = descriptor_compatibility_with_case(
            &desc,
            &surface,
            &self.solver.projection_ids,
            &self.solver.case_selection,
        ) {
            self.workspace.status = format!("{} disabled: {reason}", desc.title);
            return;
        }
        let report = run_solver_in_session(
            &mut self.solver,
            &desc,
            &surface,
            &self.world.assignment,
            self.world.surface_key(),
        );
        let timeline = report.to_timeline();
        self.workspace.status = format!(
            "{} · {:?} · solve {:.2} ms (instrumented)",
            report.solver, report.outcome, report.solve_ms
        );
        self.playback.load(timeline);
        self.solver.last_report = Some(report);
        self.enter_run();
    }

    /// Advances the session Agent→Goal seed and re-resolves assignments
    /// (session-only; not LDtk).
    pub fn reroll_goals(&mut self) {
        reroll_assignment_seed(&mut self.world.assignment);
        let _ = self.world.refresh_assignments();
        self.invalidate_results();
        self.workspace.status = format!(
            "rerolled goals · seed {:x} · rev {}",
            self.world.assignment.seed, self.world.assignment.revision
        );
    }

    /// Writes dirty LDtk documents. Returns `true` only when the save
    /// succeeds.
    pub fn save(&mut self) -> bool {
        match self.world.save() {
            Ok(()) => {
                self.workspace.status = "saved".into();
                true
            }
            Err(err) => {
                self.workspace.status = format!("save failed; changes remain dirty: {err}");
                false
            }
        }
    }

    /// Allows quit only when the document is clean; otherwise prompts
    /// save/discard.
    pub fn request_quit(&mut self) -> bool {
        if self.world.is_dirty() {
            self.workspace.status = "unsaved changes; use :w then :q, or :e! to discard".into();
            false
        } else {
            true
        }
    }

    /// Reloads the project from disk, dropping unpersisted patches, and
    /// invalidates results.
    pub fn discard(&mut self) {
        match self.world.discard() {
            Ok(()) => {
                self.invalidate_results();
                self.workspace.status = "discarded".into();
            }
            Err(err) => self.workspace.status = err.to_string(),
        }
    }

    /// Parses and runs the colon-command buffer, then returns to Normal mode.
    ///
    /// Returns `true` only when the TUI should quit (`:q` / successful
    /// `:wq`).
    pub fn execute_command(&mut self) -> bool {
        let cmd = parse_command(&self.workspace.command_buffer);
        self.workspace.command_buffer.clear();
        self.enter_normal();
        match cmd {
            Command::Write => {
                self.save();
                false
            }
            Command::Quit => self.request_quit(),
            Command::WriteQuit => self.save() && !self.world.is_dirty(),
            Command::Discard => {
                self.discard();
                false
            }
            Command::RerollGoals => {
                self.reroll_goals();
                false
            }
            Command::Set { name, value } => {
                self.apply_session_setting(&name, &value);
                false
            }
            Command::Help => {
                self.workspace.mode = Mode::Help;
                false
            }
            Command::Unknown(other) => {
                self.workspace.status = format!("unknown command: {other}");
                false
            }
        }
    }

    /// Cycles the cursor cell through walkable IntGrid values, dirties the
    /// document, and invalidates results.
    pub fn paint_cycle(&mut self, forward: bool) {
        let Ok(surface) = self.world.active_surface() else {
            return;
        };
        let (cx, cy) = self.workspace.cursor;
        let index = (cy * surface.grid_width + cx) as usize;
        if index >= surface.int_grid_csv.len() {
            return;
        }
        let current = surface.int_grid_csv[index];
        let old_terrain = surface.terrain(current);
        let order = surface.value_mapping.walkable_cycle_order();
        if order.is_empty() {
            self.workspace.status = "no walkable values to cycle".into();
            return;
        }
        let pos = order.iter().position(|v| *v == current).unwrap_or(0);
        let next = if forward {
            order[(pos + 1) % order.len()]
        } else {
            order[(pos + order.len() - 1) % order.len()]
        };
        let new_terrain = surface.terrain(next);
        let patch = DocumentPatch::SetIntGridCell {
            level_pointer: surface.level_iid.clone(),
            layer_iid: surface.int_grid_layer_iid.clone(),
            index,
            old: current as i64,
            new: next as i64,
        };
        match self.world.apply(patch) {
            Ok(()) => {
                if let (Some(old), Some(new)) = (old_terrain, new_terrain) {
                    self.solver.apply_grid_delta(
                        condor_grid::Point::new(cx as usize, cy as usize),
                        old,
                        new,
                        self.world.surface_key(),
                    );
                }
                self.invalidate_results();
                self.workspace.status = format!("cell ({cx},{cy}) = {next}");
            }
            Err(err) => self.workspace.status = err.to_string(),
        }
    }

    /// Toggles the cursor cell between blocked and prior walkable IntGrid
    /// values (`x` in Edit mode).
    ///
    /// Remembers the previous walkable value in `prior_walkable` so a second
    /// toggle restores it.
    pub fn toggle_blocked(&mut self) {
        let Ok(surface) = self.world.active_surface() else {
            return;
        };
        let Some(blocked) = surface.value_mapping.lowest_blocked() else {
            self.workspace.status = "no blocked IntGrid value mapped (x disabled)".into();
            return;
        };
        let (cx, cy) = self.workspace.cursor;
        let index = (cy * surface.grid_width + cx) as usize;
        if index >= surface.int_grid_csv.len() {
            return;
        }
        let current = surface.int_grid_csv[index];
        let old_terrain = surface.terrain(current);
        let cell_key = (surface.level_iid.clone(), index);
        let new = if matches!(surface.terrain(current), Some(TerrainKind::Blocked)) {
            self.workspace
                .prior_walkable
                .remove(&cell_key)
                .unwrap_or_else(|| {
                    surface
                        .value_mapping
                        .walkable_cycle_order()
                        .into_iter()
                        .next()
                        .unwrap_or(0)
                })
        } else {
            self.workspace.prior_walkable.insert(cell_key, current);
            blocked
        };
        let new_terrain = surface.terrain(new);
        let patch = DocumentPatch::SetIntGridCell {
            level_pointer: surface.level_iid.clone(),
            layer_iid: surface.int_grid_layer_iid.clone(),
            index,
            old: current as i64,
            new: new as i64,
        };
        match self.world.apply(patch) {
            Ok(()) => {
                if let (Some(old), Some(new)) = (old_terrain, new_terrain) {
                    self.solver.apply_grid_delta(
                        condor_grid::Point::new(cx as usize, cy as usize),
                        old,
                        new,
                        self.world.surface_key(),
                    );
                }
                self.invalidate_results();
                self.workspace.status = format!("toggle ({cx},{cy}) -> {new}");
            }
            Err(err) => self.workspace.status = err.to_string(),
        }
    }

    /// Starts typing a session-only manual IntGrid→terrain mapping for the
    /// cursor cell's value.
    pub fn begin_mapping_edit(&mut self) {
        let Ok(surface) = self.world.active_surface() else {
            return;
        };
        let value = self.cursor_int_grid_value(&surface);
        let default = match surface.value_mapping.manual.get(&value) {
            Some(TerrainKind::Blocked) => "blocked".to_string(),
            Some(TerrainKind::Walkable { height, cost }) => format!("walkable {height} {cost}"),
            None => match surface.terrain(value) {
                Some(TerrainKind::Blocked) => "blocked".to_string(),
                Some(TerrainKind::Walkable { height, cost }) => {
                    format!("walkable {height} {cost}")
                }
                None => "walkable 0 1".to_string(),
            },
        };
        self.workspace.mapping_edit_buffer = Some(default);
        self.workspace.status = format!(
            "map IntGrid value {value}: blocked | walkable <height> <positive-cost>; Enter applies"
        );
    }

    /// Commits the mapping edit buffer as a session IntGrid override and
    /// invalidates results.
    pub fn apply_mapping_edit(&mut self) {
        let Some(input) = self.workspace.mapping_edit_buffer.take() else {
            return;
        };
        let kind = match parse_terrain_mapping(&input) {
            Ok(kind) => kind,
            Err(err) => {
                self.workspace.status = err;
                return;
            }
        };
        let Ok(surface) = self.world.active_surface() else {
            return;
        };
        let value = self.cursor_int_grid_value(&surface);
        match self.world.set_manual_int_grid_mapping(value, kind.clone()) {
            Ok(()) => {
                self.invalidate_results();
                self.workspace.status =
                    format!("manual mapping {value} = {}", terrain_label(&kind));
            }
            Err(err) => self.workspace.status = err.to_string(),
        }
    }

    /// Removes the session-only manual IntGrid mapping for the cursor cell's
    /// value, if any.
    pub fn clear_mapping_override(&mut self) {
        let Ok(surface) = self.world.active_surface() else {
            return;
        };
        let value = self.cursor_int_grid_value(&surface);
        if self.world.manual_int_grid_mapping.contains_key(&value) {
            self.world.clear_manual_int_grid_mapping(value);
            self.invalidate_results();
            self.workspace.status = format!("cleared manual mapping for {value}");
        } else {
            self.workspace.status = format!("IntGrid value {value} has no manual mapping");
        }
    }

    fn cursor_int_grid_value(&self, surface: &crate::document::ActiveSurface) -> i32 {
        let index =
            (self.workspace.cursor.1 * surface.grid_width + self.workspace.cursor.0) as usize;
        surface.int_grid_csv.get(index).copied().unwrap_or(0)
    }

    /// Selects an entity at the cursor, cycling overlapping entities deterministically.
    pub fn select_entity_at_cursor(&mut self) {
        let Ok(surface) = self.world.active_surface() else {
            return;
        };
        let (cx, cy) = self.workspace.cursor;
        let matches: Vec<_> = surface
            .entities
            .iter()
            .filter(|entity| entity.grid == (cx, cy))
            .collect();
        if matches.is_empty() {
            self.workspace.selected_entity = None;
            self.workspace.status = format!("no entity at {cx},{cy}");
            return;
        }
        let current = self.workspace.selected_entity.as_deref();
        let next = matches
            .iter()
            .position(|entity| Some(entity.iid.as_str()) == current)
            .map(|index| (index + 1) % matches.len())
            .unwrap_or(0);
        let entity = matches[next];
        self.workspace.selected_entity = Some(entity.iid.clone());
        self.workspace.selected_field = 0;
        self.workspace.selected_point = 0;
        self.workspace.status = format!("selected {} {}", entity.identifier, entity.iid);
    }

    /// Moves the selected entity by grid deltas, clamps to the level, dirties
    /// LDtk, and invalidates results.
    pub fn move_selected_entity(&mut self, dx: i64, dy: i64) {
        let Some(entity_iid) = self.workspace.selected_entity.clone() else {
            self.workspace.status = "select an entity with v before moving it".into();
            return;
        };
        let Ok(surface) = self.world.active_surface() else {
            return;
        };
        let Some(entity) = surface
            .entities
            .iter()
            .find(|entity| entity.iid == entity_iid)
        else {
            self.workspace.selected_entity = None;
            self.workspace.status = "selected entity is no longer on this level".into();
            return;
        };
        let new_grid = (
            (entity.grid.0 + dx).clamp(0, surface.grid_width.saturating_sub(1)),
            (entity.grid.1 + dy).clamp(0, surface.grid_height.saturating_sub(1)),
        );
        if new_grid == entity.grid {
            return;
        }
        let new_px = (
            entity.px.0 + (new_grid.0 - entity.grid.0) * surface.grid_size,
            entity.px.1 + (new_grid.1 - entity.grid.1) * surface.grid_size,
        );
        match self.world.move_entity(&entity_iid, new_px, new_grid) {
            Ok(()) => {
                self.workspace.cursor = new_grid;
                self.invalidate_results();
                self.workspace.status = format!("moved entity to {},{}", new_grid.0, new_grid.1);
            }
            Err(err) => self.workspace.status = err.to_string(),
        }
    }

    /// Advances the selected entity's editable scalar / `Array<Point>` field
    /// index.
    pub fn cycle_selected_field(&mut self) {
        let Some(entity_iid) = self.workspace.selected_entity.as_deref() else {
            self.workspace.status = "select an entity with v before choosing a field".into();
            return;
        };
        let Ok(surface) = self.world.active_surface() else {
            return;
        };
        let Some(entity) = surface
            .entities
            .iter()
            .find(|entity| entity.iid == entity_iid)
        else {
            return;
        };
        let fields = editable_fields(entity);
        if fields.is_empty() {
            self.workspace.status = "selected entity has no supported scalar fields".into();
            return;
        }
        self.workspace.selected_field = (self.workspace.selected_field + 1) % fields.len();
        self.workspace.status = format!(
            "field: {} ({})",
            fields[self.workspace.selected_field].identifier,
            fields[self.workspace.selected_field].type_name
        );
    }

    /// Opens the field edit buffer for the selected scalar field or selected
    /// `Array<Point>` item.
    pub fn begin_field_edit(&mut self) {
        let Some((field_id, type_name, value, _)) = self.selected_editable_field() else {
            self.workspace.status = "select an entity and supported field first".into();
            return;
        };
        if type_name == "Array<Point>" {
            let points = value.as_array().cloned().unwrap_or_default();
            if points.is_empty() {
                self.workspace.status = "point array is empty; a adds a point at the cursor".into();
                return;
            }
            self.workspace.selected_point = self.workspace.selected_point.min(points.len() - 1);
            self.workspace.editing_point = Some(self.workspace.selected_point);
            self.workspace.field_edit_buffer = Some(field_value_text(
                "Point",
                &points[self.workspace.selected_point],
            ));
            self.workspace.status = format!(
                "editing {field_id}[{}]; Enter applies, Esc cancels",
                self.workspace.selected_point
            );
            return;
        }
        self.workspace.field_edit_buffer = Some(field_value_text(&type_name, &value));
        self.workspace.status =
            format!("editing {field_id} ({type_name}); Enter applies, Esc cancels");
    }

    /// Applies the field edit buffer to LDtk entity data and invalidates solver
    /// results.
    pub fn apply_field_edit(&mut self) {
        let Some(input) = self.workspace.field_edit_buffer.take() else {
            return;
        };
        if let Some(point_index) = self.workspace.editing_point.take() {
            self.apply_point_array_item(point_index, &input);
            return;
        }
        let Some((field_id, type_name, old_value, can_be_null)) = self.selected_editable_field()
        else {
            self.workspace.status = "selected field is no longer available".into();
            return;
        };
        let Some(entity_iid) = self.workspace.selected_entity.clone() else {
            return;
        };
        let value = match if input.trim().is_empty() && can_be_null {
            Ok(Value::Null)
        } else {
            parse_field_value(&type_name, &input)
        } {
            Ok(value) => value,
            Err(err) => {
                self.workspace.status = err;
                return;
            }
        };
        let _ = old_value;
        match self.world.set_entity_field(&entity_iid, &field_id, value) {
            Ok(()) => {
                self.invalidate_results();
                self.workspace.status = format!("updated {field_id}");
            }
            Err(err) => self.workspace.status = err.to_string(),
        }
    }

    fn selected_editable_field(&self) -> Option<(String, String, Value, bool)> {
        let entity_iid = self.workspace.selected_entity.as_deref()?;
        let surface = self.world.active_surface().ok()?;
        let entity = surface
            .entities
            .iter()
            .find(|entity| entity.iid == entity_iid)?;
        let fields = editable_fields(entity);
        if fields.is_empty() {
            return None;
        }
        let field = fields.get(self.workspace.selected_field % fields.len())?;
        Some((
            field.identifier.clone(),
            field.type_name.clone(),
            field.value.clone().unwrap_or(Value::Null),
            field.can_be_null,
        ))
    }

    /// Whether the selected editable field is an LDtk `Array<Point>`
    /// (point-array keybinds apply).
    pub fn selected_field_is_point_array(&self) -> bool {
        matches!(
            self.selected_editable_field(),
            Some((_, type_name, _, _)) if type_name == "Array<Point>"
        )
    }

    /// Inserts a point at the cursor into the selected `Array<Point>` field
    /// after the selection.
    pub fn add_point_to_selected_field(&mut self) {
        let cursor = self.workspace.cursor;
        let Some((_, type_name, value, _)) = self.selected_editable_field() else {
            self.workspace.status = "select an Array<Point> field first".into();
            return;
        };
        if type_name != "Array<Point>" {
            self.workspace.status = "a is available only for Array<Point> fields".into();
            return;
        }
        let mut points = value.as_array().cloned().unwrap_or_default();
        let insert_at = insert_point_after_selected(
            &mut points,
            self.workspace.selected_point,
            json!({ "cx": cursor.0, "cy": cursor.1 }),
        );
        self.workspace.selected_point = insert_at;
        self.apply_point_array(points);
    }

    /// Removes the selected item from the active `Array<Point>` field and
    /// invalidates results.
    pub fn delete_selected_point(&mut self) {
        let Some((_, type_name, value, _)) = self.selected_editable_field() else {
            self.workspace.status = "select an Array<Point> field first".into();
            return;
        };
        if type_name != "Array<Point>" {
            self.workspace.status = "d is available only for Array<Point> fields".into();
            return;
        }
        let mut points = value.as_array().cloned().unwrap_or_default();
        if points.is_empty() {
            self.workspace.status = "point array is already empty".into();
            return;
        }
        let index = self.workspace.selected_point.min(points.len() - 1);
        points.remove(index);
        self.workspace.selected_point = index.saturating_sub(1).min(points.len().saturating_sub(1));
        self.apply_point_array(points);
    }

    /// Reorders the selected `Array<Point>` item by `delta` slots (Edit-mode J/K).
    pub fn move_selected_point(&mut self, delta: isize) {
        let Some((_, type_name, value, _)) = self.selected_editable_field() else {
            self.workspace.status = "select an Array<Point> field first".into();
            return;
        };
        if type_name != "Array<Point>" {
            self.workspace.status = "J/K are available only for Array<Point> fields".into();
            return;
        }
        let mut points = value.as_array().cloned().unwrap_or_default();
        if points.len() < 2 {
            return;
        }
        let index = self.workspace.selected_point.min(points.len() - 1);
        let target = if delta.is_negative() {
            index.saturating_sub(delta.unsigned_abs())
        } else {
            (index + delta as usize).min(points.len() - 1)
        };
        if target != index {
            points.swap(index, target);
            self.workspace.selected_point = target;
            self.apply_point_array(points);
        }
    }

    fn apply_point_array_item(&mut self, point_index: usize, input: &str) {
        let point = match parse_field_value("Point", input) {
            Ok(value) => value,
            Err(err) => {
                self.workspace.status = err;
                return;
            }
        };
        let Some((_, type_name, value, _)) = self.selected_editable_field() else {
            return;
        };
        if type_name != "Array<Point>" {
            self.workspace.status = "selected field is no longer Array<Point>".into();
            return;
        }
        let mut points = value.as_array().cloned().unwrap_or_default();
        if point_index >= points.len() {
            self.workspace.status = "selected point is no longer available".into();
            return;
        }
        points[point_index] = point;
        self.workspace.selected_point = point_index;
        self.apply_point_array(points);
    }

    fn apply_point_array(&mut self, points: Vec<Value>) {
        let Some((field_id, type_name, old_value, _)) = self.selected_editable_field() else {
            return;
        };
        if type_name != "Array<Point>" {
            return;
        }
        let Some(entity_iid) = self.workspace.selected_entity.clone() else {
            return;
        };
        let _ = old_value;
        match self
            .world
            .set_entity_field(&entity_iid, &field_id, Value::Array(points))
        {
            Ok(()) => {
                self.invalidate_results();
                self.workspace.status = format!("updated {field_id} point array");
            }
            Err(err) => self.workspace.status = err.to_string(),
        }
    }

    /// Explicit Agent→Goal link: selected Agent to the Goal under the cursor.
    ///
    /// Session assignment only; advances query revision and invalidates
    /// results.
    pub fn link_selected_agent(&mut self) {
        // A selected Agent links to the Goal under the current cursor.
        let Ok(surface) = self.world.active_surface() else {
            return;
        };
        let agent_iid = self.workspace.selected_entity.clone();
        let Some(agent_iid) = agent_iid else {
            self.workspace.status = "select an Agent with v before linking".into();
            return;
        };
        if !surface
            .agents(&self.world.assignment.config)
            .iter()
            .any(|agent| agent.iid == agent_iid)
        {
            self.workspace.status = "selected entity is not an Agent".into();
            return;
        }
        let cursor = self.workspace.cursor;
        let goal_iid = surface
            .goals(&self.world.assignment.config)
            .iter()
            .find(|goal| goal.grid == cursor)
            .map(|g| g.iid.clone());
        if goal_iid.is_none() {
            self.workspace.status = "move cursor to the Goal to link".into();
            return;
        }
        match self.world.set_goal_link(&agent_iid, goal_iid.as_deref()) {
            Ok(()) => {
                self.solver
                    .advance_query_revision(self.world.case_revision());
                self.invalidate_results();
                self.workspace.status = format!("linked {agent_iid} → {goal_iid:?}");
            }
            Err(err) => self.workspace.status = err.to_string(),
        }
    }

    /// Clears the explicit Goal link on the selected Agent (session assignment
    /// only).
    pub fn unlink_selected_agent(&mut self) {
        let Ok(surface) = self.world.active_surface() else {
            return;
        };
        let agent_iid = self.workspace.selected_entity.clone();
        let Some(agent_iid) = agent_iid else {
            self.workspace.status = "select an Agent with v before unlinking".into();
            return;
        };
        if !surface
            .agents(&self.world.assignment.config)
            .iter()
            .any(|agent| agent.iid == agent_iid)
        {
            self.workspace.status = "selected entity is not an Agent".into();
            return;
        }
        match self.world.set_goal_link(&agent_iid, None) {
            Ok(()) => {
                self.solver
                    .advance_query_revision(self.world.case_revision());
                self.invalidate_results();
                self.workspace.status = format!("unlinked {agent_iid}");
            }
            Err(err) => self.workspace.status = err.to_string(),
        }
    }

    /// Flags an external-editor handoff when the document is clean (terminal
    /// owner suspends first).
    pub fn request_external_editor(&mut self) {
        if self.world.is_dirty() {
            self.workspace.status = "save or discard before opening the external editor".into();
            return;
        }
        self.external_editor_requested = true;
        self.workspace.status = "suspending terminal for external editor".into();
    }

    /// Consumes a pending external-editor request for the terminal owner.
    pub fn take_external_editor_request(&mut self) -> bool {
        std::mem::take(&mut self.external_editor_requested)
    }

    /// Called only by the terminal owner after raw mode and the alternate screen are suspended.
    pub fn open_external_editor(&mut self) {
        match self.world.open_in_external_editor() {
            Ok(()) => {
                self.invalidate_results();
                self.workspace.status = "reloaded after external editor".into();
            }
            Err(err) => self.workspace.status = err.to_string(),
        }
    }

    /// Compact Agent→Goal status for chrome: agent count, explicit links, and
    /// seed when used.
    pub fn assignment_summary(&self) -> String {
        let mut parts = Vec::new();
        let mut explicit = 0;
        let mut seeded = 0;
        for goal in self.world.assignment.resolved.values() {
            match goal {
                crate::document::ResolvedGoal::Explicit(_) => explicit += 1,
                crate::document::ResolvedGoal::SeededRandom(_) => seeded += 1,
                _ => {}
            }
        }
        parts.push(format!("{} Agents", self.world.assignment.resolved.len()));
        if explicit > 0 {
            parts.push(format!("{explicit} explicit"));
        }
        if seeded > 0 {
            parts.push(format!("seed {:x}", self.world.assignment.seed));
        }
        parts.join(" · ")
    }

    /// Replaces session identifier remaps, re-resolves Agent→Goal, and
    /// invalidates results.
    pub fn set_assignment_config(&mut self, config: AssignmentConfig) {
        self.world.assignment.config = config;
        let _ = self.world.refresh_assignments();
        self.invalidate_results();
    }

    fn apply_session_setting(&mut self, name: &str, value: &str) {
        let ids = &mut self.solver.projection_ids;
        let assignment = &mut ids.assignment;
        let updated = match name {
            "agent" => {
                assignment.agent_identifier = value.into();
                true
            }
            "goal" => {
                assignment.goal_identifier = value.into();
                true
            }
            "agent-goal-ref" => {
                assignment.goal_field_identifier = value.into();
                true
            }
            "obstacle" => {
                ids.obstacle = value.into();
                true
            }
            "obstacle-vertices" => {
                ids.obstacle_vertices = value.into();
                true
            }
            "nav-cell" => {
                ids.nav_cell = value.into();
                true
            }
            "nav-cell-vertices" => {
                ids.nav_cell_vertices = value.into();
                true
            }
            "nav-cell-enabled" => {
                ids.nav_cell_enabled = value.into();
                true
            }
            "nav-portal" => {
                ids.nav_portal = value.into();
                true
            }
            "portal-cell-a" => {
                ids.portal_cell_a = value.into();
                true
            }
            "portal-cell-b" => {
                ids.portal_cell_b = value.into();
                true
            }
            "portal-left" => {
                ids.portal_left = value.into();
                true
            }
            "portal-right" => {
                ids.portal_right = value.into();
                true
            }
            "portal-enabled" => {
                ids.portal_enabled = value.into();
                true
            }
            _ => false,
        };
        if updated {
            self.world.assignment.config = assignment.clone();
            if let Err(err) = self.world.refresh_assignments() {
                self.workspace.status = format!("identifier mapping rejected: {err}");
            } else {
                self.invalidate_results();
                self.workspace.status = format!("session mapping {name} = {value}");
            }
            return;
        }
        let setting: Result<(), String> = match name {
            "budget" => match value {
                "off" | "none" => {
                    self.solver.settings.budget_expansions = None;
                    Ok(())
                }
                _ => value
                    .parse::<usize>()
                    .map(|limit| self.solver.settings.budget_expansions = Some(limit))
                    .map_err(|_| "expected an expansion count".into()),
            },
            "hpa-cluster" => parse_positive(value, "cluster size")
                .map(|size| self.solver.settings.hpa_cluster_size = size),
            "flow-limit" => parse_positive(value, "step limit")
                .map(|limit| self.solver.settings.flow_max_steps = limit),
            "mapf-horizon" => parse_positive(value, "timestep horizon")
                .map(|horizon| self.solver.settings.mapf_max_timesteps = horizon),
            "mapf-objective" => match value {
                "sum-of-costs" => {
                    self.solver.settings.mapf_objective =
                        condor_grid::MapfObjective::SumOfCosts;
                    Ok(())
                }
                "makespan" => {
                    self.solver.settings.mapf_objective = condor_grid::MapfObjective::Makespan;
                    Ok(())
                }
                _ => Err("expected sum-of-costs or makespan".into()),
            },
            "tra-policy" => match crate::solver::TraCachePolicy::ALL
                .iter()
                .copied()
                .find(|policy| policy.label() == value)
            {
                Some(policy) => {
                    self.solver.settings.tra_cache_policy = policy;
                    Ok(())
                }
                None => Err("unknown TRA* policy".into()),
            },
            _ => Err(
                "unknown setting; use agent, goal, agent-goal-ref, obstacle, nav-cell, nav-portal, budget, hpa-cluster, flow-limit, mapf-objective, mapf-horizon, or tra-policy".into(),
            ),
        };
        match setting {
            Ok(()) => {
                self.invalidate_results();
                self.workspace.status = format!("session setting {name} = {value}");
            }
            Err(err) => self.workspace.status = format!("invalid {name}: {err}"),
        }
    }

    /// Why the selected solver cannot run on the active surface / projection,
    /// if disabled.
    pub fn selected_solver_disabled_reason(&self) -> Option<String> {
        let surface = self.world.active_surface().ok()?;
        let mut selection = self.solver.case_selection.clone();
        ensure_legal_case_selection(
            &surface,
            &self.world.assignment.config.agent_identifier,
            &mut selection,
        );
        descriptor_compatibility_with_case(
            self.solver.descriptor(),
            &surface,
            &self.solver.projection_ids,
            &selection,
        )
        .err()
    }

    /// True when the selected solver can run on the active surface.
    pub fn selected_solver_compatible(&self) -> bool {
        self.selected_solver_disabled_reason().is_none()
    }

    /// Steps the solver session by one registry entry (does not skip
    /// incompatible descriptors).
    ///
    /// Incompatible selections stay selected so the operator can browse the
    /// full list; status and chrome report whether the pick can run.
    pub fn cycle_solver(&mut self, forward: bool) {
        if forward {
            self.solver.next();
        } else {
            self.solver.prev();
        }
        self.workspace.status = match self.selected_solver_disabled_reason() {
            Some(reason) => format!(
                "solver {}/{}: {} · disabled: {reason}",
                self.solver.selected + 1,
                all_descriptors().len(),
                self.solver.descriptor().id
            ),
            None => format!(
                "solver {}/{}: {} ({})",
                self.solver.selected + 1,
                all_descriptors().len(),
                self.solver.descriptor().title,
                self.solver.descriptor().id
            ),
        };
    }
}

fn editable_fields(entity: &crate::document::EntityView) -> Vec<&crate::document::FieldView> {
    entity
        .fields
        .iter()
        .filter(|field| {
            (!field.is_array
                && matches!(
                    field.type_name.as_str(),
                    "Int"
                        | "Float"
                        | "Bool"
                        | "String"
                        | "Text"
                        | "Multilines"
                        | "FilePath"
                        | "Point"
                ))
                || (field.is_array && field.type_name == "Array<Point>")
        })
        .collect()
}

fn insert_point_after_selected(points: &mut Vec<Value>, selected: usize, point: Value) -> usize {
    let insert_at = if points.is_empty() {
        0
    } else {
        selected.min(points.len() - 1) + 1
    };
    points.insert(insert_at, point);
    insert_at
}

fn parse_positive(value: &str, label: &str) -> Result<usize, String> {
    match value.parse::<usize>() {
        Ok(value) if value > 0 => Ok(value),
        _ => Err(format!("expected a positive {label}")),
    }
}

fn field_value_text(type_name: &str, value: &Value) -> String {
    match type_name {
        "Point" => value
            .get("cx")
            .zip(value.get("cy"))
            .map(|(x, y)| format!("{},{}", x.as_i64().unwrap_or(0), y.as_i64().unwrap_or(0)))
            .unwrap_or_default(),
        "String" | "Text" | "Multilines" | "FilePath" => value.as_str().unwrap_or_default().into(),
        _ if value.is_null() => String::new(),
        _ => value.to_string(),
    }
}

fn parse_field_value(type_name: &str, input: &str) -> Result<Value, String> {
    match type_name {
        "Int" => input
            .parse::<i64>()
            .map(|value| json!(value))
            .map_err(|_| "Int field requires an integer".into()),
        "Float" => input
            .parse::<f64>()
            .map(|value| json!(value))
            .map_err(|_| "Float field requires a number".into()),
        "Bool" => input
            .parse::<bool>()
            .map(|value| json!(value))
            .map_err(|_| "Bool field requires true or false".into()),
        "String" | "Text" | "Multilines" | "FilePath" => Ok(json!(input)),
        "Point" => {
            let (x, y) = input
                .split_once(',')
                .ok_or_else(|| "Point requires cx,cy".to_string())?;
            let cx = x
                .trim()
                .parse::<i64>()
                .map_err(|_| "Point cx must be an integer")?;
            let cy = y
                .trim()
                .parse::<i64>()
                .map_err(|_| "Point cy must be an integer")?;
            Ok(json!({ "cx": cx, "cy": cy }))
        }
        other => Err(format!("unsupported editable field type: {other}")),
    }
}

fn parse_terrain_mapping(input: &str) -> Result<TerrainKind, String> {
    let words = input.split_whitespace().collect::<Vec<_>>();
    match words.as_slice() {
        ["blocked"] | ["b"] => Ok(TerrainKind::Blocked),
        ["walkable", height, cost] | ["w", height, cost] => {
            let height = height
                .parse::<u32>()
                .map_err(|_| "mapping height must be a nonnegative u32".to_string())?;
            let cost = cost
                .parse::<u32>()
                .map_err(|_| "mapping cost must be a positive u32".to_string())?;
            if cost == 0 {
                return Err("mapping cost must be a positive u32".into());
            }
            Ok(TerrainKind::Walkable { height, cost })
        }
        _ => Err("mapping syntax: blocked | walkable <height> <positive-cost>".into()),
    }
}

fn terrain_label(kind: &TerrainKind) -> String {
    match kind {
        TerrainKind::Blocked => "blocked".into(),
        TerrainKind::Walkable { height, cost } => format!("walkable h={height} c={cost}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_and_point_field_text_is_typed_before_patching() {
        assert_eq!(parse_field_value("Int", "42").unwrap(), json!(42));
        assert_eq!(parse_field_value("Bool", "true").unwrap(), json!(true));
        assert_eq!(
            parse_field_value("Point", "3, 7").unwrap(),
            json!({ "cx": 3, "cy": 7 })
        );
        assert!(parse_field_value("Point", "not-a-point").is_err());
    }

    #[test]
    fn manual_mapping_text_requires_positive_walkable_cost() {
        assert_eq!(
            parse_terrain_mapping("blocked").unwrap(),
            TerrainKind::Blocked
        );
        assert_eq!(
            parse_terrain_mapping("walkable 2 3").unwrap(),
            TerrainKind::Walkable { height: 2, cost: 3 }
        );
        assert!(parse_terrain_mapping("walkable 2 0").is_err());
    }

    #[test]
    fn point_array_insert_uses_selected_item_not_tail() {
        let mut points = vec![json!({"cx": 0, "cy": 0}), json!({"cx": 2, "cy": 0})];
        let inserted = insert_point_after_selected(&mut points, 0, json!({"cx": 1, "cy": 0}));
        assert_eq!(inserted, 1);
        assert_eq!(points[1], json!({"cx": 1, "cy": 0}));
        assert_eq!(points[2], json!({"cx": 2, "cy": 0}));
    }
}
