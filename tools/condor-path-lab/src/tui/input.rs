//! Path Lab key dispatch. Overlays consume input before pane and mode bindings.

use condor_tui::{KeyBinding, Tone};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::app::{App, Mode};

use super::bindings::{
    BROWSER, CANVAS, CHOICES, DETAIL, EDIT, GLOBAL, PICKERS, TIMELINE, UiCommand,
};
use super::browser::{picker_items, rows};
use super::state::{Overlay, PathFocus, PickerKind, SearchState};

/// Routes key presses and repeats, ignoring releases. Returns `true` only
/// when the app accepts a quit request.
pub fn handle_key(app: &mut App, key: KeyEvent) -> bool {
    if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
        return false;
    }
    if app.workspace.overlay.is_some() {
        return handle_overlay(app, key);
    }
    if key.code == KeyCode::Esc {
        if app.workspace.mode == Mode::Edit {
            app.enter_normal();
        }
        return false;
    }
    if let Some(command) = KeyBinding::command_for(PICKERS, key) {
        dispatch(app, command);
        return false;
    }
    let focus = app
        .workspace
        .focus
        .current()
        .copied()
        .unwrap_or(PathFocus::Canvas);
    if let Some(preview) = app.solver.last_report.as_ref().and_then(|r| r.preview()) {
        // Preview ticket keys take precedence over the timeline's step aliases.
        if let Some(command) = KeyBinding::command_for(CHOICES, key) {
            return dispatch(app, command);
        }
        // Playing from the canvas keeps it visible in compact layouts.
        if focus == PathFocus::Canvas
            && matches!(
                preview.decision,
                crate::solver::preview::Decision::Ranked { .. }
                    | crate::solver::preview::Decision::Clearance(_)
                    | crate::solver::preview::Decision::Shortcut { .. }
                    | crate::solver::preview::Decision::Turns { .. }
                    | crate::solver::preview::Decision::Backups { .. }
                    | crate::solver::preview::Decision::Cheapest { .. }
                    | crate::solver::preview::Decision::Interchangeable { .. }
                    | crate::solver::preview::Decision::Departures(_)
                    | crate::solver::preview::Decision::Reroute(_)
                    | crate::solver::preview::Decision::Classes { .. }
                    | crate::solver::preview::Decision::Detours { .. }
                    | crate::solver::preview::Decision::Repair { .. }
                    | crate::solver::preview::Decision::Visits { .. }
                    | crate::solver::preview::Decision::Field { .. }
                    | crate::solver::preview::Decision::Split { .. }
            )
            && app.playback.timeline.is_some()
            && KeyBinding::command_for(TIMELINE, key) == Some(UiCommand::PlayPause)
        {
            return dispatch(app, UiCommand::PlayPause);
        }
    }
    let focused = match focus {
        PathFocus::Canvas => CANVAS,
        PathFocus::Browser => BROWSER,
        PathFocus::Detail => DETAIL,
        PathFocus::Timeline => TIMELINE,
    };
    if let Some(command) = KeyBinding::command_for(focused, key) {
        dispatch(app, command);
        return false;
    }
    if app.workspace.mode == Mode::Edit
        && let Some(command) = KeyBinding::command_for(EDIT, key)
    {
        dispatch(app, command);
        return false;
    }
    if let Some(command) = KeyBinding::command_for(GLOBAL, key) {
        return dispatch(app, command);
    }
    false
}

fn handle_overlay(app: &mut App, key: KeyEvent) -> bool {
    match app.workspace.overlay.clone().expect("overlay checked") {
        Overlay::Help { mut scroll } => match key.code {
            KeyCode::Esc | KeyCode::Char('?') => app.workspace.overlay = None,
            KeyCode::Char('q') => return app.request_quit(),
            KeyCode::Char('j') | KeyCode::Down => {
                scroll = scroll.saturating_add(1);
                app.workspace.overlay = Some(Overlay::Help { scroll });
            }
            KeyCode::Char('k') | KeyCode::Up => {
                scroll = scroll.saturating_sub(1);
                app.workspace.overlay = Some(Overlay::Help { scroll });
            }
            KeyCode::Char('J') | KeyCode::PageDown => {
                scroll = scroll.saturating_add(10);
                app.workspace.overlay = Some(Overlay::Help { scroll });
            }
            KeyCode::Char('K') | KeyCode::PageUp => {
                scroll = scroll.saturating_sub(10);
                app.workspace.overlay = Some(Overlay::Help { scroll });
            }
            _ => {}
        },
        Overlay::Picker(picker) => handle_picker(app, picker, key),
        Overlay::Search(mut search) => match key.code {
            KeyCode::Esc => {
                app.workspace.browser.filter = search.original_query;
                app.workspace.overlay = None;
            }
            KeyCode::Enter => {
                app.workspace.browser.filter = search.draft.text().to_owned();
                app.workspace.overlay = None;
                sync_browser_selection(app, 0);
            }
            _ => {
                edit_line(&mut search.draft, key);
                app.workspace.overlay = Some(Overlay::Search(search));
            }
        },
        Overlay::Command(mut edit) => match key.code {
            KeyCode::Esc => app.workspace.overlay = None,
            KeyCode::Enter => return app.execute_command(),
            _ => {
                edit_line(&mut edit, key);
                app.workspace.overlay = Some(Overlay::Command(edit));
            }
        },
        Overlay::FieldEdit(mut field) => match key.code {
            KeyCode::Esc => {
                app.workspace.overlay = None;
                app.workspace.status = "field edit cancelled".into();
                app.workspace.status_tone = Tone::Muted;
            }
            KeyCode::Enter => app.apply_field_edit(),
            _ => {
                edit_line(&mut field.edit, key);
                app.workspace.overlay = Some(Overlay::FieldEdit(field));
            }
        },
        Overlay::MappingEdit(mut mapping) => match key.code {
            KeyCode::Esc => {
                app.workspace.overlay = None;
                app.workspace.status = "mapping edit cancelled".into();
                app.workspace.status_tone = Tone::Muted;
            }
            KeyCode::Enter => app.apply_mapping_edit(),
            _ => {
                edit_line(&mut mapping.edit, key);
                app.workspace.overlay = Some(Overlay::MappingEdit(mapping));
            }
        },
    }
    false
}

fn handle_picker(app: &mut App, mut picker: super::state::PickerState, key: KeyEvent) {
    if let Some(mut filter) = picker.filter_edit.take() {
        match key.code {
            KeyCode::Esc => {
                picker.query = filter.original_query;
                picker.selected_id = picker.filter_original_selected_id.take();
                app.workspace.overlay = Some(Overlay::Picker(picker));
                return;
            }
            KeyCode::Enter => {
                picker.query = filter.draft.text().to_owned();
                picker.filter_original_selected_id = None;
            }
            _ => {
                edit_line(&mut filter.draft, key);
                picker.filter_edit = Some(filter);
            }
        }
        app.workspace.overlay = Some(Overlay::Picker(picker));
        sync_picker_selection(app, 0);
        return;
    }
    let items = picker_items(app, picker.kind, &picker.query);
    let selected = picker
        .selected_id
        .as_deref()
        .and_then(|id| items.iter().position(|item| item.id == id))
        .unwrap_or_else(|| picker.nav.selected().min(items.len().saturating_sub(1)));
    picker.nav.select(items.len(), selected);
    match key.code {
        KeyCode::Esc => {
            app.workspace.overlay = None;
            app.workspace.status = "picker cancelled".into();
            app.workspace.status_tone = Tone::Muted;
            return;
        }
        KeyCode::Char('/') => picker.start_filter_edit(),
        KeyCode::Char('c') => {
            picker.query.clear();
            picker.nav.reset();
        }
        KeyCode::Char('j') | KeyCode::Down => picker.nav.move_by(items.len(), 1),
        KeyCode::Char('k') | KeyCode::Up => picker.nav.move_by(items.len(), -1),
        KeyCode::Char('J') | KeyCode::PageDown => picker
            .nav
            .move_by(items.len(), picker.nav.page_len() as isize),
        KeyCode::Char('K') | KeyCode::PageUp => picker
            .nav
            .move_by(items.len(), -(picker.nav.page_len() as isize)),
        KeyCode::Home => picker.nav.select(items.len(), 0),
        KeyCode::End => picker
            .nav
            .select(items.len(), items.len().saturating_sub(1)),
        KeyCode::Enter | KeyCode::Char(' ') => {
            if let Some(item) = items.get(picker.nav.selected()) {
                let kind = picker.kind;
                let id = item.id.clone();
                app.apply_picker_selection(kind, &id);
            }
            return;
        }
        _ => {}
    }
    picker.selected_id = items.get(picker.nav.selected()).map(|item| item.id.clone());
    app.workspace.overlay = Some(Overlay::Picker(picker));
}

fn sync_picker_selection(app: &mut App, delta: isize) {
    let Some(Overlay::Picker(mut picker)) = app.workspace.overlay.clone() else {
        return;
    };
    let query = picker
        .filter_edit
        .as_ref()
        .map_or(picker.query.as_str(), |filter| filter.draft.text());
    let items = picker_items(app, picker.kind, query);
    picker.nav.move_by(items.len(), delta);
    picker.selected_id = items.get(picker.nav.selected()).map(|item| item.id.clone());
    app.workspace.overlay = Some(Overlay::Picker(picker));
}

fn dispatch(app: &mut App, command: UiCommand) -> bool {
    match command {
        UiCommand::Quit => return app.request_quit(),
        UiCommand::Help => app.open_help(),
        UiCommand::Command => app.open_command(),
        UiCommand::Preview => {
            app.workspace.overlay = Some(Overlay::Command(super::state::LineEdit::new("preview ")));
        }
        UiCommand::PreviousChoice => app.cycle_preview(false),
        UiCommand::NextChoice => app.cycle_preview(true),
        UiCommand::PreviousTicket | UiCommand::NextTicket => {
            app.cycle_ticket(command == UiCommand::NextTicket);
        }
        UiCommand::NextFocus => {
            app.workspace.focus.next_focus();
        }
        UiCommand::PreviousFocus => {
            app.workspace.focus.previous_focus();
        }
        UiCommand::ToggleEdit => {
            if app.workspace.mode == Mode::Edit {
                app.enter_normal();
            } else {
                app.enter_edit();
            }
        }
        UiCommand::Run => app.run_selected_solver(),
        UiCommand::PickLevel => app.open_picker_kind(PickerKind::Level),
        UiCommand::PickTerrain => app.open_picker_kind(PickerKind::Terrain),
        UiCommand::PickEntity => app.open_picker_kind(PickerKind::Entity),
        UiCommand::PickAssignment => app.open_picker_kind(PickerKind::Assignment),
        UiCommand::PickSolver => app.open_picker_kind(PickerKind::Solver),
        UiCommand::PickResult => app.open_picker_kind(PickerKind::ResultAgent),
        UiCommand::Left | UiCommand::Right | UiCommand::Up | UiCommand::Down => {
            dispatch_direction(app, command)
        }
        UiCommand::PageUp => dispatch_page(app, -1),
        UiCommand::PageDown => dispatch_page(app, 1),
        UiCommand::Activate => dispatch_activate(app),
        UiCommand::Search => {
            app.workspace.overlay = Some(Overlay::Search(SearchState {
                original_query: app.workspace.browser.filter.clone(),
                draft: super::state::LineEdit::new(&app.workspace.browser.filter),
            }));
        }
        UiCommand::ClearSearch => {
            app.workspace.browser.filter.clear();
            sync_browser_selection(app, 0);
        }
        UiCommand::Home => select_browser_index(app, 0),
        UiCommand::End => {
            let count = rows(app).len();
            select_browser_index(app, count.saturating_sub(1));
        }
        UiCommand::NumericOverlay => {
            app.workspace.show_numeric_overlay = !app.workspace.show_numeric_overlay;
        }
        UiCommand::PaintNext => app.paint_cycle(true),
        UiCommand::PaintPrevious => app.paint_cycle(false),
        UiCommand::ToggleBlocked => app.toggle_blocked(),
        UiCommand::EditMapping => app.begin_mapping_edit(),
        UiCommand::ClearMapping => app.clear_mapping_override(),
        UiCommand::EditField => app.begin_field_edit(),
        UiCommand::AddPoint => app.add_point_to_selected_field(),
        UiCommand::DeletePoint => app.delete_selected_point(),
        UiCommand::LinkGoal => app.open_picker_kind(PickerKind::Goal),
        UiCommand::UnlinkGoal => app.unlink_selected_agent(),
        UiCommand::Undo => undo(app),
        UiCommand::Redo => redo(app),
        UiCommand::MoveEditLeft | UiCommand::MoveEntityLeft => app.move_selected_entity(-1, 0),
        UiCommand::MoveEditRight | UiCommand::MoveEntityRight => app.move_selected_entity(1, 0),
        UiCommand::MoveEditUp if app.selected_field_is_point_array() => {
            app.move_selected_point(-1);
        }
        UiCommand::MoveEditDown if app.selected_field_is_point_array() => {
            app.move_selected_point(1);
        }
        UiCommand::MoveEditUp | UiCommand::MoveEntityUp => app.move_selected_entity(0, -1),
        UiCommand::MoveEditDown | UiCommand::MoveEntityDown => app.move_selected_entity(0, 1),
        UiCommand::PlayPause => app.playback.toggle_play(),
        UiCommand::JumpFirst => app.playback.jump_first(),
        UiCommand::JumpFinal => app.playback.jump_final(),
        UiCommand::SeekBack => app
            .playback
            .seek_relative(-(app.playback.final_turn() as isize / 10).max(1)),
        UiCommand::SeekForward => app
            .playback
            .seek_relative((app.playback.final_turn() as isize / 10).max(1)),
        UiCommand::Slower => app.playback.slower(),
        UiCommand::Faster => app.playback.faster(),
    }
    false
}

fn dispatch_direction(app: &mut App, command: UiCommand) {
    match app
        .workspace
        .focus
        .current()
        .copied()
        .unwrap_or(PathFocus::Canvas)
    {
        PathFocus::Canvas => {
            let (dx, dy) = match command {
                UiCommand::Left => (-1, 0),
                UiCommand::Right => (1, 0),
                UiCommand::Up => (0, -1),
                UiCommand::Down => (0, 1),
                _ => return,
            };
            app.move_cursor(dx, dy);
        }
        PathFocus::Browser => match command {
            UiCommand::Up => sync_browser_selection(app, -1),
            UiCommand::Down => sync_browser_selection(app, 1),
            UiCommand::Left => set_browser_expanded(app, false),
            UiCommand::Right => set_browser_expanded(app, true),
            _ => {}
        },
        PathFocus::Detail => match command {
            UiCommand::Up => app.move_path_step(-1),
            UiCommand::Down => app.move_path_step(1),
            _ => {}
        },
        PathFocus::Timeline => match command {
            UiCommand::Left => app.playback.step_back(),
            UiCommand::Right => app.playback.step_forward(),
            _ => {}
        },
    }
}

fn dispatch_page(app: &mut App, direction: isize) {
    match app
        .workspace
        .focus
        .current()
        .copied()
        .unwrap_or(PathFocus::Canvas)
    {
        PathFocus::Browser => {
            let delta = app.workspace.browser.nav.page_len() as isize * direction;
            sync_browser_selection(app, delta);
        }
        PathFocus::Detail => {
            let delta = app.workspace.browser.path_step_nav.page_len() as isize * direction;
            app.move_path_step(delta);
        }
        PathFocus::Timeline => {
            let delta = (app.playback.final_turn() as isize / 10).max(1) * direction;
            app.playback.seek_relative(delta);
        }
        PathFocus::Canvas => {}
    }
}

fn dispatch_activate(app: &mut App) {
    match app
        .workspace
        .focus
        .current()
        .copied()
        .unwrap_or(PathFocus::Canvas)
    {
        PathFocus::Canvas => app.select_entity_at_cursor(),
        PathFocus::Browser => {
            let visible = rows(app);
            let selected = app
                .workspace
                .browser
                .selected
                .clone()
                .and_then(|id| visible.iter().find(|row| row.id == id).cloned())
                .or_else(|| visible.get(app.workspace.browser.nav.selected()).cloned());
            if let Some(row) = selected {
                if row.expandable {
                    let expanded = app.workspace.browser.expanded.contains(&row.id);
                    if expanded {
                        app.workspace.browser.expanded.remove(&row.id);
                    } else {
                        app.workspace.browser.expanded.insert(row.id.clone());
                    }
                } else {
                    app.activate_browser_node(&row.id);
                }
            }
        }
        PathFocus::Detail => app.move_path_step(0),
        PathFocus::Timeline => app.playback.toggle_play(),
    }
}

fn sync_browser_selection(app: &mut App, delta: isize) {
    let visible = rows(app);
    let stable_index = app
        .workspace
        .browser
        .selected
        .as_ref()
        .and_then(|selected| visible.iter().position(|row| &row.id == selected));
    let current = stable_index.unwrap_or_else(|| {
        app.workspace
            .browser
            .nav
            .selected()
            .min(visible.len().saturating_sub(1))
    });
    app.workspace.browser.nav.select(visible.len(), current);
    app.workspace.browser.nav.move_by(visible.len(), delta);
    // A filter refresh (zero delta) keeps the selected id even if the
    // highlight has to move to a different visible row.
    if delta != 0 || app.workspace.browser.selected.is_none() || stable_index.is_some() {
        app.workspace.browser.selected = visible
            .get(app.workspace.browser.nav.selected())
            .map(|row| row.id.clone());
    }
    app.workspace.browser.detail_scroll = 0;
    app.workspace.browser.selected_path_agent = match &app.workspace.browser.selected {
        Some(super::state::BrowserNodeId::ResultPath(agent)) => Some(agent.clone()),
        _ => None,
    };
}

fn select_browser_index(app: &mut App, index: usize) {
    let visible = rows(app);
    app.workspace.browser.nav.select(visible.len(), index);
    app.workspace.browser.selected = visible
        .get(app.workspace.browser.nav.selected())
        .map(|row| row.id.clone());
}

fn set_browser_expanded(app: &mut App, expanded: bool) {
    let Some(selected) = app.workspace.browser.selected.clone() else {
        return;
    };
    if rows(app)
        .iter()
        .any(|row| row.id == selected && row.expandable)
    {
        if expanded {
            app.workspace.browser.expanded.insert(selected);
        } else {
            app.workspace.browser.expanded.remove(&selected);
        }
    }
}

fn edit_line(edit: &mut super::state::LineEdit, key: KeyEvent) {
    match key.code {
        KeyCode::Backspace => edit.backspace(),
        KeyCode::Left => edit.move_left(),
        KeyCode::Right => edit.move_right(),
        KeyCode::Char(character) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
            edit.insert(character);
        }
        _ => {}
    }
}

fn undo(app: &mut App) {
    match app.world.undo() {
        Ok(true) => {
            app.invalidate_results();
            app.workspace.status = "undo".into();
            app.workspace.status_tone = Tone::Success;
        }
        Ok(false) => {
            app.workspace.status = "nothing to undo".into();
            app.workspace.status_tone = Tone::Muted;
        }
        Err(err) => {
            app.workspace.status = err.to_string();
            app.workspace.status_tone = Tone::Error;
        }
    }
}

fn redo(app: &mut App) {
    match app.world.redo() {
        Ok(true) => {
            app.invalidate_results();
            app.workspace.status = "redo".into();
            app.workspace.status_tone = Tone::Success;
        }
        Ok(false) => {
            app.workspace.status = "nothing to redo".into();
            app.workspace.status_tone = Tone::Muted;
        }
        Err(err) => {
            app.workspace.status = err.to_string();
            app.workspace.status_tone = Tone::Error;
        }
    }
}
