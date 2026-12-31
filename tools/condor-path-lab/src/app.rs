//! Path Lab editor actions for one LDtk project and its active level.
//!
//! [`App`] applies authored edits through [`WorldSession`]. Terrain overrides,
//! solver settings, previews, and route playback stay in memory.

use std::collections::BTreeMap;
use std::path::Path;

use condor_tui::{FocusCycle, Tone};
use serde_json::{Value, json};

use crate::command::{Command, parse_command};
use crate::document::{
    AssignmentConfig, DocumentError, DocumentPatch, TerrainKind, WorldSession,
    reroll_assignment_seed,
};
use crate::playback::{PlaybackState, TurnClock};
use crate::solver::preview::{Decision, SavedPins, ShortcutResult, run_preview};
use crate::solver::{
    SolverSession, all_descriptors, descriptor_compatibility_with_case,
    ensure_legal_case_selection, run_solver_in_session,
};
use crate::tui::state::{
    BrowserNodeId, BrowserState, FieldEditState, LineEdit, MappingEditState, Overlay, PathFocus,
    PickerKind, PickerState,
};

/// Persistent Path Lab interaction mode.
///
/// Help, pickers, searches, commands, and value editors are temporary
/// [`Overlay`] values so closing them returns to the invoking base mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Browse the active LDtk level without mutating authored data.
    Normal,
    /// Author IntGrid cells, entities, fields, and session terrain mappings.
    Edit,
}

/// Transient TUI workspace: base mode, focused pane, browser, overlays, and status.
///
/// Survives only for the process lifetime; never written into LDtk or sidecars.
#[derive(Debug, Clone)]
pub struct WorkspaceState {
    /// Persistent browse/edit capability mode.
    pub mode: Mode,
    /// One visible modal interaction layered over the base mode.
    pub overlay: Option<Overlay>,
    /// Keyboard focus across panes available in the current responsive layout.
    pub focus: FocusCycle<PathFocus>,
    /// Stable tree selection, expansion, filters, and viewports.
    pub browser: BrowserState,
    /// Cell under the editing cursor.
    pub cursor: (i64, i64),
    /// Top-left cell of the canvas viewport (camera).
    pub camera: (i64, i64),
    /// Last rendered canvas viewport in cells, used to keep the cursor visible.
    pub canvas_viewport: (usize, usize),
    /// Selected entity iid, independent of subsequent cursor movement.
    pub selected_entity: Option<String>,
    /// Status-line message for the current operation.
    pub status: String,
    /// Semantic presentation tone for [`Self::status`].
    pub status_tone: Tone,
    /// Replace terrain dots for nonzero IntGrid values with a digit or `#`.
    pub show_numeric_overlay: bool,
    /// IntGrid value before blocking, keyed by level iid and cell index.
    pub prior_walkable: BTreeMap<(String, usize), i32>,
    /// Index among editable fields, including `Array<Point>` fields.
    pub selected_field: usize,
    /// Selected point inside an `Array<Point>` field.
    pub selected_point: usize,
}

impl Default for WorkspaceState {
    fn default() -> Self {
        Self {
            mode: Mode::Normal,
            overlay: None,
            focus: FocusCycle::new([PathFocus::Canvas, PathFocus::Browser, PathFocus::Detail]),
            browser: BrowserState::default(),
            cursor: (0, 0),
            camera: (0, 0),
            canvas_viewport: (1, 1),
            selected_entity: None,
            status: "ready".into(),
            status_tone: Tone::Neutral,
            show_numeric_overlay: false,
            prior_walkable: BTreeMap::new(),
            selected_field: 0,
            selected_point: 0,
        }
    }
}

/// Coordinates LDtk edits, solver runs, and previews in the interactive session.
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
    saved_pins: Option<SavedPins>,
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
            saved_pins: None,
            external_editor_requested: false,
        };
        app.workspace.status = format!(
            "loaded {} · {} levels",
            app.world.root_path.display(),
            app.world.levels.len()
        );
        Ok(app)
    }

    /// Plain-text session title with `PLAY` in place of the mode while playing.
    pub fn title_line(&self) -> String {
        let handle = self.world.active_handle();
        let dirty = if self.world.is_dirty() { " [+]" } else { "" };
        let mode = match self.workspace.mode {
            Mode::Normal => "NORMAL",
            Mode::Edit => "EDIT",
        };
        let mode = if self.playback.clock == TurnClock::Playing {
            "PLAY"
        } else {
            mode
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
        self.workspace.overlay = None;
        self.workspace.status =
            "edit: +/− cycle walkable · x toggle blocked · u/Ctrl-r undo/redo".into();
        self.workspace.status_tone = Tone::Accent;
    }

    /// Returns to Normal mode and closes the current overlay.
    pub fn enter_normal(&mut self) {
        self.workspace.mode = Mode::Normal;
        self.workspace.overlay = None;
    }

    /// Focuses route playback without introducing another persistent mode.
    pub fn focus_timeline(&mut self) {
        self.workspace.overlay = None;
        self.workspace.focus.set_visible([
            PathFocus::Canvas,
            PathFocus::Browser,
            PathFocus::Detail,
            PathFocus::Timeline,
        ]);
        self.workspace.focus.focus(&PathFocus::Timeline);
        self.workspace.status =
            "timeline: Space play/pause · h/l step · 0/$ jump · [/] speed · r rerun".into();
        self.workspace.status_tone = Tone::Accent;
    }

    /// Opens colon-command entry over the current base mode.
    pub fn open_command(&mut self) {
        self.workspace.overlay = Some(Overlay::Command(LineEdit::default()));
    }

    /// Opens the solver picker without changing the applied selection.
    pub fn open_picker(&mut self) {
        self.open_picker_kind(PickerKind::Solver);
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

    /// Opens a stable-ID picker for one Path Lab domain.
    pub fn open_picker_kind(&mut self, kind: PickerKind) {
        let mut picker = PickerState::new(kind);
        picker.selected_id = self.picker_applied_id(kind);
        self.workspace.overlay = Some(Overlay::Picker(picker));
        self.workspace.status = format!("{} picker", picker_kind_label(kind));
        self.workspace.status_tone = Tone::Reference;
    }

    /// Opens scrollable in-app help over the current base mode.
    pub fn open_help(&mut self) {
        self.workspace.overlay = Some(Overlay::Help { scroll: 0 });
    }

    fn picker_applied_id(&self, kind: PickerKind) -> Option<String> {
        match kind {
            PickerKind::Level => Some(self.world.active_handle().iid.clone()),
            PickerKind::Terrain => self
                .world
                .active_surface()
                .ok()
                .map(|surface| self.cursor_int_grid_value(&surface).to_string()),
            PickerKind::Entity | PickerKind::Assignment => self.workspace.selected_entity.clone(),
            PickerKind::Goal => self
                .workspace
                .selected_entity
                .as_ref()
                .and_then(|agent| self.world.assignment.resolved.get(agent))
                .and_then(crate::document::ResolvedGoal::goal_iid)
                .map(str::to_owned),
            PickerKind::Case => match &self.solver.case_selection {
                crate::solver::CaseSelection::One(id) => Some(id.clone()),
                crate::solver::CaseSelection::AllIndependent => Some("__all__".into()),
            },
            PickerKind::Solver => Some(self.solver.descriptor().id.to_string()),
            PickerKind::ResultAgent => {
                self.workspace
                    .browser
                    .selected_path_agent
                    .clone()
                    .or_else(|| {
                        self.solver
                            .last_report
                            .as_ref()
                            .and_then(|report| report.agents.keys().next().cloned())
                    })
            }
        }
    }

    /// Applies one stable picker item and closes the picker on success.
    pub fn apply_picker_selection(&mut self, kind: PickerKind, id: &str) {
        let previous_status = self.workspace.status.clone();
        let applied = match kind {
            PickerKind::Level => self
                .world
                .levels
                .iter()
                .position(|level| level.iid == id)
                .is_some_and(|index| self.select_level(index)),
            PickerKind::Terrain => id
                .parse::<i32>()
                .ok()
                .is_some_and(|value| self.select_terrain_value(value)),
            PickerKind::Entity | PickerKind::Assignment => self.select_entity_by_iid(id),
            PickerKind::Case => {
                self.solver.case_selection = if id == "__all__" {
                    crate::solver::CaseSelection::AllIndependent
                } else {
                    crate::solver::CaseSelection::One(id.to_owned())
                };
                self.invalidate_results();
                self.workspace.browser.selected = Some(BrowserNodeId::Case(id.to_owned()));
                self.workspace.status = format!("case {id}");
                self.workspace.status_tone = Tone::Reference;
                true
            }
            PickerKind::Solver => {
                let selected = all_descriptors()
                    .iter()
                    .position(|descriptor| descriptor.id.0 == id);
                if let Some(selected) = selected {
                    self.solver.selected = selected;
                    self.workspace.browser.selected_path_agent = None;
                    self.workspace.browser.path_step_nav.reset();
                    self.workspace.browser.selected = Some(BrowserNodeId::Solver(id.to_owned()));
                    self.workspace.status = self.selected_solver_disabled_reason().map_or_else(
                        || format!("solver {} ✓ compatible", self.solver.descriptor().title),
                        |reason| format!("solver {} × {reason}", self.solver.descriptor().title),
                    );
                    self.workspace.status_tone = if self.selected_solver_compatible() {
                        Tone::Success
                    } else {
                        Tone::Error
                    };
                    true
                } else {
                    false
                }
            }
            PickerKind::ResultAgent => self.select_result_agent(id),
            PickerKind::Goal => self.link_selected_agent_to_goal(id),
        };
        if applied {
            self.workspace.overlay = None;
        } else if self.workspace.status == previous_status {
            self.workspace.status =
                format!("{} item is no longer available", picker_kind_label(kind));
            self.workspace.status_tone = Tone::Error;
        }
    }

    fn select_level(&mut self, index: usize) -> bool {
        match self.world.select_level(index) {
            Ok(()) => {
                self.reset_level_workspace();
                if let Ok(surface) = self.world.active_surface() {
                    self.sync_case_selection(&surface);
                }
                self.invalidate_results();
                self.workspace.browser.selected =
                    Some(BrowserNodeId::Level(self.world.active_handle().iid.clone()));
                self.workspace.status = format!("level {}", self.world.active_handle().identifier);
                self.workspace.status_tone = Tone::Reference;
                true
            }
            Err(err) => {
                self.workspace.status = err.to_string();
                self.workspace.status_tone = Tone::Error;
                false
            }
        }
    }

    fn select_terrain_value(&mut self, value: i32) -> bool {
        let position = self.world.active_surface().ok().and_then(|surface| {
            surface
                .int_grid_csv
                .iter()
                .position(|candidate| *candidate == value)
                .map(|index| {
                    (
                        index as i64 % surface.grid_width,
                        index as i64 / surface.grid_width,
                    )
                })
        });
        let Some(position) = position else {
            return false;
        };
        self.workspace.cursor = position;
        self.workspace.browser.selected_path_agent = None;
        self.workspace.browser.path_step_nav.reset();
        self.workspace.browser.selected = Some(BrowserNodeId::TerrainValue(value));
        if let Ok(surface) = self.world.active_surface() {
            self.ensure_cursor_visible(&surface);
        }
        self.workspace.focus.focus(&PathFocus::Canvas);
        self.workspace.status = format!("terrain value {value} at {},{}", position.0, position.1);
        self.workspace.status_tone = Tone::Reference;
        true
    }

    fn select_entity_by_iid(&mut self, iid: &str) -> bool {
        let position = self.world.active_surface().ok().and_then(|surface| {
            surface
                .entities
                .iter()
                .find(|entity| entity.iid == iid)
                .map(|entity| entity.grid)
        });
        let Some(position) = position else {
            return false;
        };
        self.dismiss_preview();
        self.workspace.selected_entity = Some(iid.to_owned());
        self.workspace.selected_field = 0;
        self.workspace.selected_point = 0;
        self.workspace.cursor = position;
        self.workspace.browser.selected_path_agent = None;
        self.workspace.browser.path_step_nav.reset();
        self.workspace.browser.selected = Some(BrowserNodeId::Entity(iid.to_owned()));
        if let Ok(surface) = self.world.active_surface() {
            self.ensure_cursor_visible(&surface);
        }
        self.workspace.status = format!("selected entity {iid}");
        self.workspace.status_tone = Tone::Reference;
        true
    }

    fn select_result_agent(&mut self, iid: &str) -> bool {
        let has_route = self
            .solver
            .last_report
            .as_ref()
            .and_then(|report| report.agents.get(iid))
            .map(|outcome| outcome.route().is_some());
        let Some(has_route) = has_route else {
            return false;
        };
        if let Some(preview) = self
            .solver
            .last_report
            .as_mut()
            .and_then(|r| r.shared_preview.as_mut())
            && let Decision::Reroute(c) = &preview.decision
            && let Some(index) = c.orders.iter().position(|order| order.iid == iid)
        {
            preview.selected = index;
        }
        self.workspace.browser.selected_path_agent = has_route.then(|| iid.to_owned());
        self.workspace.browser.path_step_nav.reset();
        self.workspace.browser.selected = Some(if has_route {
            BrowserNodeId::ResultPath(iid.to_owned())
        } else {
            BrowserNodeId::ResultAgent(iid.to_owned())
        });
        self.workspace.status = format!("result agent {iid}");
        self.workspace.status_tone = Tone::Reference;
        true
    }

    /// Applies the default action for a selected browser leaf.
    pub fn activate_browser_node(&mut self, id: &BrowserNodeId) {
        self.workspace.browser.selected = Some(id.clone());
        match id {
            BrowserNodeId::Level(iid) => self.apply_picker_selection(PickerKind::Level, iid),
            BrowserNodeId::TerrainValue(value) => {
                self.apply_picker_selection(PickerKind::Terrain, &value.to_string());
            }
            BrowserNodeId::Entity(iid) | BrowserNodeId::Assignment(iid) => {
                self.apply_picker_selection(PickerKind::Entity, iid);
            }
            BrowserNodeId::Solver(id) => self.apply_picker_selection(PickerKind::Solver, id),
            BrowserNodeId::ResultAgent(iid) | BrowserNodeId::ResultPath(iid) => {
                if self.select_result_agent(iid) {
                    self.workspace.focus.focus(&PathFocus::Detail);
                    if matches!(
                        self.workspace.browser.selected.as_ref(),
                        Some(BrowserNodeId::ResultPath(_))
                    ) {
                        self.move_path_step(0);
                    }
                }
            }
            BrowserNodeId::Field {
                entity_iid,
                def_uid,
            } => {
                let editable_index = self.world.active_surface().ok().and_then(|surface| {
                    surface
                        .entities
                        .iter()
                        .find(|entity| &entity.iid == entity_iid)
                        .and_then(|entity| {
                            editable_fields(entity)
                                .iter()
                                .position(|field| field.def_uid == *def_uid)
                        })
                });
                self.select_entity_by_iid(entity_iid);
                self.workspace.browser.selected = Some(id.clone());
                if let Some(index) = editable_index {
                    self.workspace.selected_field = index;
                    self.workspace.status = "editable field selected · i edits".into();
                    self.workspace.status_tone = Tone::Accent;
                } else {
                    self.workspace.status = "field is read-only in Path Lab".into();
                    self.workspace.status_tone = Tone::Muted;
                }
            }
            BrowserNodeId::Case(case) => {
                self.apply_picker_selection(PickerKind::Case, case);
            }
            BrowserNodeId::TopLevel(_)
            | BrowserNodeId::Category(_)
            | BrowserNodeId::ResultSummary => {}
        }
    }

    /// Seeks to the selected path sample's turn and moves the cursor if the
    /// sample maps to a grid cell. With no path selected, scrolls the detail pane.
    pub fn move_path_step(&mut self, delta: isize) {
        let Some(agent) = self.workspace.browser.selected_path_agent.clone() else {
            self.workspace.browser.detail_scroll = if delta.is_negative() {
                self.workspace
                    .browser
                    .detail_scroll
                    .saturating_sub(delta.unsigned_abs())
            } else {
                self.workspace
                    .browser
                    .detail_scroll
                    .saturating_add(delta as usize)
            };
            return;
        };
        let route = self
            .solver
            .last_report
            .as_ref()
            .and_then(|report| report.agents.get(&agent))
            .and_then(crate::solver::AgentOutcome::route);
        let Some(route) = route else {
            return;
        };
        self.workspace
            .browser
            .path_step_nav
            .move_by(route.len(), delta);
        let Some(point) = route
            .get(self.workspace.browser.path_step_nav.selected())
            .copied()
        else {
            return;
        };
        self.playback.seek(point.turn());
        if let Ok(surface) = self.world.active_surface()
            && let Some((x, y)) =
                point.as_grid_cell_in_layer(surface.grid_size, surface.layer_offset)
        {
            self.workspace.cursor = (x as i64, y as i64);
            self.ensure_cursor_visible(&surface);
        }
        self.workspace.status = format!(
            "path {agent} step {} · turn {}",
            self.workspace.browser.path_step_nav.selected(),
            point.turn()
        );
        self.workspace.status_tone = Tone::Accent;
    }

    /// Moves the grid cursor within the active level bounds (no-op without a
    /// surface).
    pub fn move_cursor(&mut self, dx: i64, dy: i64) {
        if let Ok(surface) = self.world.active_surface() {
            self.workspace.cursor.0 =
                (self.workspace.cursor.0 + dx).clamp(0, surface.grid_width.saturating_sub(1));
            self.workspace.cursor.1 =
                (self.workspace.cursor.1 + dy).clamp(0, surface.grid_height.saturating_sub(1));
            self.ensure_cursor_visible(&surface);
        }
    }

    /// Records the rendered canvas viewport and keeps the cursor inside it.
    pub fn set_canvas_viewport(&mut self, width: usize, height: usize) {
        self.workspace.canvas_viewport = (width.max(1), height.max(1));
        if let Ok(surface) = self.world.active_surface() {
            self.ensure_cursor_visible(&surface);
        }
    }

    fn ensure_cursor_visible(&mut self, surface: &crate::document::ActiveSurface) {
        let (width, height) = self.workspace.canvas_viewport;
        let (cursor_x, cursor_y) = self.workspace.cursor;
        let (mut camera_x, mut camera_y) = self.workspace.camera;
        if cursor_x < camera_x {
            camera_x = cursor_x;
        } else if cursor_x >= camera_x + width as i64 {
            camera_x = cursor_x + 1 - width as i64;
        }
        if cursor_y < camera_y {
            camera_y = cursor_y;
        } else if cursor_y >= camera_y + height as i64 {
            camera_y = cursor_y + 1 - height as i64;
        }
        let max_x = surface.grid_width.saturating_sub(width as i64).max(0);
        let max_y = surface.grid_height.saturating_sub(height as i64).max(0);
        self.workspace.camera = (camera_x.clamp(0, max_x), camera_y.clamp(0, max_y));
    }

    fn reset_level_workspace(&mut self) {
        self.saved_pins = None;
        self.workspace.cursor = (0, 0);
        self.workspace.camera = (0, 0);
        self.workspace.selected_entity = None;
        self.workspace.selected_field = 0;
        self.workspace.selected_point = 0;
        self.workspace.browser.selected_path_agent = None;
        self.workspace.browser.path_step_nav.reset();
    }

    /// Clears the report, playback, and path-step navigation after an input change.
    /// Saved pins track edits between previews so undo cannot revive a lost post.
    pub fn invalidate_results(&mut self) {
        if let Some(pins) = &mut self.saved_pins {
            pins.observe(&self.world);
        }
        self.solver.last_report = None;
        self.playback.clear();
        self.workspace.browser.selected_path_agent = None;
        self.workspace.browser.path_step_nav.reset();
    }

    fn dismiss_preview(&mut self) {
        if self
            .solver
            .last_report
            .as_ref()
            .is_some_and(|r| r.preview().is_some())
        {
            self.invalidate_results();
        }
    }

    fn preview(&mut self, input: &str) {
        if input == "clear" {
            self.dismiss_preview();
            self.saved_pins = None;
            self.workspace.status = "preview and pins cleared".into();
            self.workspace.status_tone = Tone::Reference;
            return;
        }
        self.invalidate_results();
        let result = self
            .world
            .active_surface()
            .map_err(|e| e.to_string())
            .and_then(|surface| {
                self.sync_case_selection(&surface);
                run_preview(
                    &self.world,
                    &surface,
                    &self.solver,
                    self.workspace.selected_entity.as_deref(),
                    input,
                    &mut self.saved_pins,
                )
            });
        match result {
            Ok(report) => self.show_preview(report),
            Err(reason) => {
                self.workspace.status = reason;
                self.workspace.status_tone = Tone::Error;
            }
        }
    }

    fn show_preview(&mut self, report: crate::solver::RunReport) {
        let preview = report.preview().expect("editor report");
        let accepted = report.outcome == crate::BatchRunOutcome::AllFound;
        self.playback.clear();
        self.workspace.browser.path_step_nav.reset();
        if report
            .agents
            .values()
            .any(|outcome| outcome.route().is_some())
        {
            self.playback.load(report.to_timeline());
        }
        self.workspace.focus.focus(&PathFocus::Canvas);
        self.workspace.status = if let Some(round) = preview.round() {
            if let Some([x, y]) = round.marker() {
                self.workspace.cursor = (x as i64, y as i64);
            }
            format!("{} · {}", round.label(), preview.summary())
        } else if let Decision::Departures(departure) = &preview.decision {
            departure.detail()
        } else if let Decision::Reroute(closure) = &preview.decision {
            closure.detail()
        } else if let Decision::Clearance(plan) = &preview.decision {
            let [x, y] = plan.start;
            self.workspace.cursor = (x as i64, y as i64);
            "Original · pause all required IDs".into()
        } else if let Decision::Shortcut { result, .. } = &preview.decision {
            match result {
                ShortcutResult::Found { kept_indices, .. } => {
                    format!("Keep {kept_indices:?} · {}", preview.input)
                }
                ShortcutResult::Refused { .. } => preview.input.clone(),
            }
        } else if matches!(preview.decision, Decision::Interchangeable { .. }) {
            format!("Preview · {} · links unchanged", preview.input)
        } else if matches!(preview.decision, Decision::Fares { .. }) {
            "Start free · no repeats · no playback".into()
        } else if matches!(
            preview.decision,
            Decision::Classes { .. } | Decision::Detours { .. }
        ) {
            preview.input.clone()
        } else if report.shared_preview.is_some() {
            if accepted {
                format!("{} · {} selected", preview.input, report.agents.len())
            } else {
                preview.summary()
            }
        } else {
            preview.status()
        };
        self.workspace.status_tone = if accepted {
            Tone::Success
        } else {
            Tone::Warning
        };
        self.solver.last_report = Some(report);
    }

    pub(crate) fn cycle_ticket(&mut self, forward: bool) {
        let Some(crate::solver::AgentOutcome::Preview { preview, .. }) = self
            .solver
            .last_report
            .as_mut()
            .and_then(|r| r.agents.values_mut().next())
        else {
            return;
        };
        if let Decision::Clearance(plan) = &mut preview.decision {
            let n = plan.required.len();
            if n > 1 {
                plan.ticket = (plan.ticket + if forward { 1 } else { n - 1 }) % n;
            }
        }
    }

    pub(crate) fn cycle_preview(&mut self, forward: bool) {
        let Some(report) = &mut self.solver.last_report else {
            return;
        };
        if let Some(shared) = &mut report.shared_preview {
            if !shared.cycle(forward, None) {
                return;
            }
            let selected = match &shared.decision {
                Decision::Departures(d) => Some(d.report(report.solver)),
                _ => shared.round().map(|round| round.report(report.solver)),
            };
            if let Some(selected) = selected {
                report.agents = selected.agents;
                report.outcome = selected.outcome;
                let report = self.solver.last_report.take().expect("current preview");
                self.show_preview(report);
            } else if let Some((_, monitor)) = shared.selected_monitor() {
                self.workspace.cursor = (monitor.cell[0] as i64, monitor.cell[1] as i64);
                if let Ok(surface) = self.world.active_surface() {
                    self.ensure_cursor_visible(&surface);
                }
            }
            return;
        }
        let Some(crate::solver::AgentOutcome::Preview { preview, route }) =
            report.agents.values_mut().next()
        else {
            return;
        };
        if let Some(input) = preview.decision.next_menu_input(forward) {
            self.preview(&input);
            return;
        }
        if !preview.cycle(forward, Some(route)) {
            return;
        }
        if matches!(
            preview.decision,
            Decision::Fares { .. } | Decision::Turns { .. } | Decision::Shortcut { .. }
        ) {
            // Browsing fares, thresholds, or input waypoints must not rewind playback.
            return;
        }
        self.workspace.status = if let Decision::Clearance(plan) = &preview.decision {
            let t = plan.script[preview.selected - usize::from(forward)];
            let (x, y) = route[t].as_grid_cell().unwrap();
            self.workspace.cursor = (x as i64, y as i64);
            let label = if preview.selected == plan.edits {
                "Keep New paused"
            } else if preview.selected == 0 {
                "Original"
            } else {
                "Pause required"
            };
            format!("Corner {t} → ({x},{y}) · {label}")
        } else {
            preview.status()
        };
        self.workspace.status_tone = Tone::Success;
        self.workspace.browser.path_step_nav.reset();
        if !route.is_empty() {
            self.playback.load(report.to_timeline());
        }
    }

    fn sync_case_selection(&mut self, surface: &crate::document::ActiveSurface) {
        ensure_legal_case_selection(
            surface,
            &self.world.assignment.config.agent_identifier,
            &mut self.solver.case_selection,
        );
    }

    /// Runs the selected solver and focuses the resulting timeline.
    ///
    /// Dismisses previews before checking compatibility. A failed check leaves
    /// an existing non-preview report and its playback unchanged.
    pub fn run_selected_solver(&mut self) {
        self.dismiss_preview();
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
            self.workspace.status_tone = Tone::Error;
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
        self.playback.load(timeline);
        self.solver.last_report = Some(report);
        self.focus_timeline();
        let report = self
            .solver
            .last_report
            .as_ref()
            .expect("report just stored");
        self.workspace.status = format!(
            "{} · {:?} · solve {:.2} ms (instrumented)",
            report.solver, report.outcome, report.solve_ms
        );
        self.workspace.status_tone = match report.outcome {
            crate::solver::BatchRunOutcome::AllFound => Tone::Success,
            crate::solver::BatchRunOutcome::Mixed => Tone::Warning,
            crate::solver::BatchRunOutcome::AllFailed => Tone::Error,
        };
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
        self.workspace.status_tone = Tone::Accent;
    }

    /// Saves the dirty LDtk project or external level. Returns `false` on
    /// failure, including when there is nothing to save.
    pub fn save(&mut self) -> bool {
        match self.world.save() {
            Ok(()) => {
                self.workspace.status = "saved".into();
                self.workspace.status_tone = Tone::Success;
                true
            }
            Err(err) => {
                self.workspace.status = format!("save failed; changes remain dirty: {err}");
                self.workspace.status_tone = Tone::Error;
                false
            }
        }
    }

    /// Allows quit only when the document is clean; otherwise prompts
    /// save/discard.
    pub fn request_quit(&mut self) -> bool {
        if self.world.is_dirty() {
            self.workspace.status = "unsaved changes; use :w then :q, or :e! to discard".into();
            self.workspace.status_tone = Tone::Warning;
            false
        } else {
            true
        }
    }

    /// Reloads the dirty document, if any. On success, resets the cursor and
    /// camera and clears the entity selection, saved pins, and results.
    pub fn discard(&mut self) {
        match self.world.discard() {
            Ok(()) => {
                self.invalidate_results();
                self.reset_level_workspace();
                self.workspace.status = "discarded".into();
                self.workspace.status_tone = Tone::Success;
            }
            Err(err) => {
                self.workspace.status = err.to_string();
                self.workspace.status_tone = Tone::Error;
            }
        }
    }

    /// Parses and runs the active colon-command editor.
    ///
    /// Returns `true` only when the TUI should quit (`:q` / successful
    /// `:wq`).
    pub fn execute_command(&mut self) -> bool {
        let input = match &self.workspace.overlay {
            Some(Overlay::Command(edit)) => edit.text().to_owned(),
            _ => String::new(),
        };
        self.execute_command_text(&input)
    }

    /// Executes a colon command without switching base modes. Unknown commands
    /// reopen the draft for correction. Returns `true` only to exit the TUI.
    pub fn execute_command_text(&mut self, input: &str) -> bool {
        let cmd = parse_command(input);
        self.workspace.overlay = None;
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
            Command::ExternalEdit => {
                self.request_external_editor();
                false
            }
            Command::Preview(input) => {
                self.preview(&input);
                false
            }
            Command::Set { name, value } => {
                self.apply_session_setting(&name, &value);
                false
            }
            Command::Help => {
                self.open_help();
                false
            }
            Command::Unknown(other) => {
                self.workspace.status = format!("unknown command: {other}");
                self.workspace.status_tone = Tone::Error;
                self.workspace.overlay = Some(Overlay::Command(LineEdit::new(input)));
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

    /// Blocks the cursor cell or restores its previous IntGrid value.
    /// Without a remembered value, unblocking uses the first entry in the
    /// walkable cycle, falling back to zero.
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

    /// Opens a session-only terrain override for the IntGrid value under the
    /// cursor. The override applies to the value, not just that cell.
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
        self.workspace.overlay = Some(Overlay::MappingEdit(MappingEditState {
            value,
            edit: LineEdit::new(default),
        }));
        self.workspace.status = format!(
            "map IntGrid value {value}: blocked | walkable <height> <positive-cost>; Enter applies"
        );
        self.workspace.status_tone = Tone::Accent;
    }

    /// Applies the draft as a session-only terrain override and invalidates
    /// results. An invalid mapping leaves the draft open for correction.
    pub fn apply_mapping_edit(&mut self) {
        let Some(Overlay::MappingEdit(edit)) = self.workspace.overlay.clone() else {
            return;
        };
        let kind = match parse_terrain_mapping(edit.edit.text()) {
            Ok(kind) => kind,
            Err(err) => {
                self.workspace.status = err;
                self.workspace.status_tone = Tone::Error;
                return;
            }
        };
        let value = edit.value;
        match self.world.set_manual_int_grid_mapping(value, kind.clone()) {
            Ok(()) => {
                self.workspace.overlay = None;
                self.invalidate_results();
                self.workspace.status =
                    format!("manual mapping {value} = {}", terrain_label(&kind));
                self.workspace.status_tone = Tone::Success;
            }
            Err(err) => {
                self.workspace.status = err.to_string();
                self.workspace.status_tone = Tone::Error;
            }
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

    /// Cycles through entities at the cursor in active surface order.
    pub fn select_entity_at_cursor(&mut self) {
        self.dismiss_preview();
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
        self.workspace.browser.selected_path_agent = None;
        self.workspace.browser.path_step_nav.reset();
        self.workspace.browser.selected = Some(BrowserNodeId::Entity(entity.iid.clone()));
        self.workspace.status = format!("selected {} {}", entity.identifier, entity.iid);
        self.workspace.status_tone = Tone::Reference;
    }

    /// Moves the selected entity by grid deltas, clamps to the level, dirties
    /// LDtk, and invalidates results.
    pub fn move_selected_entity(&mut self, dx: i64, dy: i64) {
        let Some(entity_iid) = self.workspace.selected_entity.clone() else {
            self.workspace.status = "select an entity before moving it".into();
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

    /// Opens the field edit buffer for the selected scalar field or selected
    /// `Array<Point>` item.
    pub fn begin_field_edit(&mut self) {
        let Some((field_id, type_name, value, can_be_null)) = self.selected_editable_field() else {
            self.workspace.status = "select an entity and supported field first".into();
            self.workspace.status_tone = Tone::Warning;
            return;
        };
        let Some(entity_iid) = self.workspace.selected_entity.clone() else {
            return;
        };
        if type_name == "Array<Point>" {
            let points = value.as_array().cloned().unwrap_or_default();
            if points.is_empty() {
                self.workspace.status = "point array is empty; a adds a point at the cursor".into();
                self.workspace.status_tone = Tone::Warning;
                return;
            }
            self.workspace.selected_point = self.workspace.selected_point.min(points.len() - 1);
            self.workspace.overlay = Some(Overlay::FieldEdit(FieldEditState {
                entity_iid,
                field_id: field_id.clone(),
                field_type: type_name,
                nullable: can_be_null,
                point_index: Some(self.workspace.selected_point),
                edit: LineEdit::new(field_value_text(
                    "Point",
                    &points[self.workspace.selected_point],
                )),
            }));
            self.workspace.status = format!(
                "editing {field_id}[{}]; Enter applies, Esc cancels",
                self.workspace.selected_point
            );
            self.workspace.status_tone = Tone::Accent;
            return;
        }
        self.workspace.overlay = Some(Overlay::FieldEdit(FieldEditState {
            entity_iid,
            field_id: field_id.clone(),
            field_type: type_name.clone(),
            nullable: can_be_null,
            point_index: None,
            edit: LineEdit::new(field_value_text(&type_name, &value)),
        }));
        self.workspace.status =
            format!("editing {field_id} ({type_name}); Enter applies, Esc cancels");
        self.workspace.status_tone = Tone::Accent;
    }

    /// Applies the field draft to LDtk and invalidates results on success.
    /// A blank nullable scalar becomes null; a point-array edit replaces one
    /// element. Errors leave the draft open for correction.
    pub fn apply_field_edit(&mut self) {
        let Some(Overlay::FieldEdit(edit)) = self.workspace.overlay.clone() else {
            return;
        };
        let value = match if let Some(point_index) = edit.point_index {
            self.edited_point_array(&edit, point_index)
        } else if edit.edit.text().trim().is_empty() && edit.nullable {
            Ok(Value::Null)
        } else {
            parse_field_value(&edit.field_type, edit.edit.text())
        } {
            Ok(value) => value,
            Err(err) => {
                self.workspace.status = err;
                self.workspace.status_tone = Tone::Error;
                return;
            }
        };
        match self
            .world
            .set_entity_field(&edit.entity_iid, &edit.field_id, value)
        {
            Ok(()) => {
                self.workspace.overlay = None;
                self.invalidate_results();
                self.workspace.status = format!("updated {}", edit.field_id);
                self.workspace.status_tone = Tone::Success;
            }
            Err(err) => {
                self.workspace.status = err.to_string();
                self.workspace.status_tone = Tone::Error;
            }
        }
    }

    fn edited_point_array(
        &self,
        edit: &FieldEditState,
        point_index: usize,
    ) -> Result<Value, String> {
        let point = parse_field_value("Point", edit.edit.text())?;
        let surface = self.world.active_surface().map_err(|err| err.to_string())?;
        let field = surface
            .entities
            .iter()
            .find(|entity| entity.iid == edit.entity_iid)
            .and_then(|entity| {
                entity
                    .fields
                    .iter()
                    .find(|field| field.identifier == edit.field_id)
            })
            .ok_or_else(|| "selected field is no longer available".to_string())?;
        if field.type_name != "Array<Point>" {
            return Err("selected field is no longer Array<Point>".into());
        }
        let mut points = field
            .value
            .as_ref()
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let Some(slot) = points.get_mut(point_index) else {
            return Err("selected point is no longer available".into());
        };
        *slot = point;
        Ok(Value::Array(points))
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

    /// Swaps the selected point with the point `delta` slots away, clamping
    /// the destination to the array bounds.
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

    /// Patches the selected Agent's LDtk Goal reference. Returns `true` on
    /// success; both entities must belong to the active level.
    pub fn link_selected_agent_to_goal(&mut self, goal_iid: &str) -> bool {
        let Some(agent_iid) = self.workspace.selected_entity.clone() else {
            self.workspace.status = "select an Agent before linking".into();
            self.workspace.status_tone = Tone::Warning;
            return false;
        };
        let Ok(surface) = self.world.active_surface() else {
            return false;
        };
        if !surface
            .agents(&self.world.assignment.config)
            .iter()
            .any(|agent| agent.iid == agent_iid)
        {
            self.workspace.status = "selected entity is not an Agent".into();
            self.workspace.status_tone = Tone::Warning;
            return false;
        }
        if !surface
            .goals(&self.world.assignment.config)
            .iter()
            .any(|goal| goal.iid == goal_iid)
        {
            self.workspace.status = "selected Goal is no longer available".into();
            self.workspace.status_tone = Tone::Error;
            return false;
        }
        match self.world.set_goal_link(&agent_iid, Some(goal_iid)) {
            Ok(()) => {
                self.solver
                    .advance_query_revision(self.world.case_revision());
                self.invalidate_results();
                self.workspace.status = format!("linked {agent_iid} → {goal_iid}");
                self.workspace.status_tone = Tone::Success;
                true
            }
            Err(err) => {
                self.workspace.status = err.to_string();
                self.workspace.status_tone = Tone::Error;
                false
            }
        }
    }

    /// Sets the selected Agent's nullable LDtk Goal reference to null.
    /// Saving persists the cleared reference, not the fallback assignment.
    pub fn unlink_selected_agent(&mut self) {
        let Ok(surface) = self.world.active_surface() else {
            return;
        };
        let agent_iid = self.workspace.selected_entity.clone();
        let Some(agent_iid) = agent_iid else {
            self.workspace.status = "select an Agent before unlinking".into();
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
            self.workspace.status_tone = Tone::Warning;
            return;
        }
        self.external_editor_requested = true;
        self.workspace.status = "suspending terminal for external editor".into();
    }

    /// Consumes a pending external-editor request for the terminal owner.
    pub fn take_external_editor_request(&mut self) -> bool {
        std::mem::take(&mut self.external_editor_requested)
    }

    /// Runs the external editor on the active level's file and reloads the project
    /// on success. The caller must suspend raw mode and the alternate screen first.
    pub fn open_external_editor(&mut self) {
        match self.world.open_in_external_editor() {
            Ok(()) => {
                self.invalidate_results();
                self.reset_level_workspace();
                if let Ok(surface) = self.world.active_surface() {
                    self.sync_case_selection(&surface);
                }
                self.workspace.status = "reloaded after external editor".into();
                self.workspace.status_tone = Tone::Success;
            }
            Err(err) => {
                self.workspace.status = err.to_string();
                self.workspace.status_tone = Tone::Error;
            }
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

    /// Changes the world's assignment identifiers and clears pins and results.
    /// The solver's projection identifiers are separate and remain unchanged.
    pub fn set_assignment_config(&mut self, config: AssignmentConfig) {
        self.saved_pins = None;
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
            self.saved_pins = None;
            self.invalidate_results();
            if let Err(err) = self.world.refresh_assignments() {
                self.workspace.status = format!("identifier mapping rejected: {err}");
            } else {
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

    /// Reports a solver incompatibility using a copy of the case selection.
    /// Returns `None` if the check passes or the active surface is unavailable.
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

    /// Returns `false` only for a reported incompatibility. If the surface
    /// is unavailable, this returns `true` even though the run cannot start.
    pub fn selected_solver_compatible(&self) -> bool {
        self.selected_solver_disabled_reason().is_none()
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

fn picker_kind_label(kind: PickerKind) -> &'static str {
    match kind {
        PickerKind::Level => "level",
        PickerKind::Terrain => "terrain",
        PickerKind::Entity => "entity",
        PickerKind::Assignment => "assignment",
        PickerKind::Case => "case",
        PickerKind::Solver => "solver",
        PickerKind::ResultAgent => "result agent",
        PickerKind::Goal => "goal",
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
