//! Keyboard routing for Normal / Edit / Run / Command / Help / Picker modes.
//!
//! Mode-local handlers mutate [`crate::app::App`] only; document I/O and solver
//! batching are invoked through app methods so this module stays side-effect free
//! beyond workspace state.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::app::{App, Mode};

/// Applies one key event. Returns true when the TUI should quit.
pub fn handle_key(app: &mut App, key: KeyEvent) -> bool {
    if key.kind != KeyEventKind::Press {
        return false;
    }

    match app.workspace.mode {
        Mode::Command => handle_command(app, key),
        Mode::Help => {
            if matches!(
                key.code,
                KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q')
            ) {
                app.enter_normal();
            }
            false
        }
        Mode::Picker => handle_picker(app, key),
        Mode::Run => handle_run(app, key),
        Mode::Edit => handle_edit(app, key),
        Mode::Normal => handle_normal(app, key),
    }
}

fn handle_normal(app: &mut App, key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL) => app.request_quit(),
        KeyCode::Char('q') => app.request_quit(),
        KeyCode::Esc => false,
        KeyCode::Char('h') | KeyCode::Left => {
            app.move_cursor(-1, 0);
            false
        }
        KeyCode::Char('l') | KeyCode::Right => {
            app.move_cursor(1, 0);
            false
        }
        KeyCode::Char('k') | KeyCode::Up => {
            app.move_cursor(0, -1);
            false
        }
        KeyCode::Char('j') | KeyCode::Down => {
            app.move_cursor(0, 1);
            false
        }
        // Capital HJKL: pan the canvas camera (top-left origin).
        KeyCode::Char('H') => {
            app.pan_camera(-1, 0);
            false
        }
        KeyCode::Char('L') => {
            app.pan_camera(1, 0);
            false
        }
        KeyCode::Char('K') => {
            app.pan_camera(0, -1);
            false
        }
        KeyCode::Char('J') => {
            app.pan_camera(0, 1);
            false
        }
        KeyCode::Char('[') => {
            app.prev_level();
            false
        }
        KeyCode::Char(']') => {
            app.next_level();
            false
        }
        KeyCode::Char('e') => {
            app.enter_edit();
            false
        }
        KeyCode::Char('E') => {
            app.request_external_editor();
            false
        }
        KeyCode::Char('v') => {
            app.select_entity_at_cursor();
            false
        }
        KeyCode::Char('a') => {
            app.open_picker();
            false
        }
        KeyCode::Char(' ') | KeyCode::Char('R') => {
            app.run_selected_solver();
            false
        }
        // Goal link was formerly capital L (now camera pan).
        KeyCode::Char('g') => {
            app.link_selected_agent();
            false
        }
        KeyCode::Char('U') => {
            app.unlink_selected_agent();
            false
        }
        KeyCode::Char(':') => {
            app.open_command();
            false
        }
        KeyCode::Char('?') => {
            app.workspace.mode = Mode::Help;
            false
        }
        KeyCode::Char('n') => {
            app.workspace.show_numeric_overlay = !app.workspace.show_numeric_overlay;
            false
        }
        _ => false,
    }
}

fn handle_edit(app: &mut App, key: KeyEvent) -> bool {
    if app.workspace.mapping_edit_buffer.is_some() {
        match key.code {
            KeyCode::Esc => {
                app.workspace.mapping_edit_buffer = None;
                app.workspace.status = "mapping edit cancelled".into();
            }
            KeyCode::Enter => app.apply_mapping_edit(),
            KeyCode::Backspace => {
                if let Some(buffer) = &mut app.workspace.mapping_edit_buffer {
                    buffer.pop();
                }
            }
            KeyCode::Char(c) => {
                if let Some(buffer) = &mut app.workspace.mapping_edit_buffer {
                    buffer.push(c);
                }
            }
            _ => {}
        }
        return false;
    }
    if app.workspace.field_edit_buffer.is_some() {
        match key.code {
            KeyCode::Esc => {
                app.workspace.field_edit_buffer = None;
                app.workspace.status = "field edit cancelled".into();
            }
            KeyCode::Enter => app.apply_field_edit(),
            KeyCode::Backspace => {
                if let Some(buffer) = &mut app.workspace.field_edit_buffer {
                    buffer.pop();
                }
            }
            KeyCode::Char(c) => {
                if let Some(buffer) = &mut app.workspace.field_edit_buffer {
                    buffer.push(c);
                }
            }
            _ => {}
        }
        return false;
    }
    match key.code {
        KeyCode::Esc => {
            app.enter_normal();
            false
        }
        // Ctrl-hjkl first: move selected entity / point (must precede plain h/j/k/l).
        KeyCode::Char('h') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.move_selected_entity(-1, 0);
            false
        }
        KeyCode::Char('l') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.move_selected_entity(1, 0);
            false
        }
        KeyCode::Char('k') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            if app.selected_field_is_point_array() {
                app.move_selected_point(-1);
            } else {
                app.move_selected_entity(0, -1);
            }
            false
        }
        KeyCode::Char('j') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            if app.selected_field_is_point_array() {
                app.move_selected_point(1);
            } else {
                app.move_selected_entity(0, 1);
            }
            false
        }
        KeyCode::Char('h') | KeyCode::Left => {
            app.move_cursor(-1, 0);
            false
        }
        KeyCode::Char('l') | KeyCode::Right => {
            app.move_cursor(1, 0);
            false
        }
        KeyCode::Char('k') | KeyCode::Up => {
            app.move_cursor(0, -1);
            false
        }
        KeyCode::Char('j') | KeyCode::Down => {
            app.move_cursor(0, 1);
            false
        }
        // Capital HJKL: pan camera.
        KeyCode::Char('H') => {
            app.pan_camera(-1, 0);
            false
        }
        KeyCode::Char('L') => {
            app.pan_camera(1, 0);
            false
        }
        KeyCode::Char('K') => {
            app.pan_camera(0, -1);
            false
        }
        KeyCode::Char('J') => {
            app.pan_camera(0, 1);
            false
        }
        KeyCode::Char('+') | KeyCode::Char('=') => {
            app.paint_cycle(true);
            false
        }
        KeyCode::Char('-') => {
            app.paint_cycle(false);
            false
        }
        KeyCode::Char('x') => {
            app.toggle_blocked();
            false
        }
        KeyCode::Char('m') => {
            app.begin_mapping_edit();
            false
        }
        KeyCode::Char('M') => {
            app.clear_mapping_override();
            false
        }
        KeyCode::Char('v') => {
            app.select_entity_at_cursor();
            false
        }
        KeyCode::Char('f') => {
            app.cycle_selected_field();
            false
        }
        KeyCode::Char('i') => {
            app.begin_field_edit();
            false
        }
        KeyCode::Enter => {
            app.begin_field_edit();
            false
        }
        KeyCode::Char('a') => {
            app.add_point_to_selected_field();
            false
        }
        KeyCode::Char('d') => {
            app.delete_selected_point();
            false
        }
        KeyCode::Char('u') => {
            match app.world.undo() {
                Ok(true) => {
                    app.invalidate_results();
                    app.workspace.status = "undo".into();
                }
                Ok(false) => app.workspace.status = "nothing to undo".into(),
                Err(err) => app.workspace.status = err.to_string(),
            }
            false
        }
        KeyCode::Char('U') | KeyCode::Char('r')
            if key.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            match app.world.redo() {
                Ok(true) => {
                    app.invalidate_results();
                    app.workspace.status = "redo".into();
                }
                Ok(false) => app.workspace.status = "nothing to redo".into(),
                Err(err) => app.workspace.status = err.to_string(),
            }
            false
        }
        KeyCode::Char(':') => {
            app.open_command();
            false
        }
        _ => false,
    }
}

fn handle_run(app: &mut App, key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Esc => {
            app.enter_normal();
            false
        }
        KeyCode::Char('H') => {
            app.pan_camera(-1, 0);
            false
        }
        KeyCode::Char('L') => {
            app.pan_camera(1, 0);
            false
        }
        KeyCode::Char('K') => {
            app.pan_camera(0, -1);
            false
        }
        KeyCode::Char('J') => {
            app.pan_camera(0, 1);
            false
        }
        KeyCode::Char(' ') => {
            app.playback.toggle_play();
            false
        }
        KeyCode::Char(',') => {
            app.playback.step_back();
            false
        }
        KeyCode::Char('.') => {
            app.playback.step_forward();
            false
        }
        KeyCode::Char('0') => {
            app.playback.jump_first();
            false
        }
        KeyCode::Char('$') => {
            app.playback.jump_final();
            false
        }
        KeyCode::Char('[') => {
            app.playback.slower();
            false
        }
        KeyCode::Char(']') => {
            app.playback.faster();
            false
        }
        KeyCode::Char('h') => {
            app.playback.step_back();
            false
        }
        KeyCode::Char('l') => {
            app.playback.step_forward();
            false
        }
        KeyCode::PageUp | KeyCode::Char('{') => {
            app.playback
                .seek_relative(-(app.playback.final_turn() as isize / 10).max(1));
            false
        }
        KeyCode::PageDown | KeyCode::Char('}') => {
            app.playback
                .seek_relative((app.playback.final_turn() as isize / 10).max(1));
            false
        }
        KeyCode::Char('r') => {
            app.playback.reset();
            false
        }
        KeyCode::Char('R') => {
            app.run_selected_solver();
            false
        }
        KeyCode::Char(':') => {
            app.open_command();
            false
        }
        KeyCode::Char('q') => app.request_quit(),
        _ => false,
    }
}

fn handle_command(app: &mut App, key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Esc => {
            app.workspace.command_buffer.clear();
            app.enter_normal();
            false
        }
        KeyCode::Enter => app.execute_command(),
        KeyCode::Backspace => {
            app.workspace.command_buffer.pop();
            false
        }
        KeyCode::Char(c) => {
            app.workspace.command_buffer.push(c);
            false
        }
        _ => false,
    }
}

fn handle_picker(app: &mut App, key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Esc => {
            app.enter_normal();
            false
        }
        KeyCode::Enter | KeyCode::Char(' ') => {
            app.run_selected_solver();
            false
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.cycle_solver(true);
            false
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.cycle_solver(false);
            false
        }
        _ => false,
    }
}
