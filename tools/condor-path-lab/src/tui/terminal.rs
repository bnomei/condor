//! Path Lab event loop and terminal handoff to the external editor.
//!
//! [`TerminalSession`] attempts to restore the host terminal on drop,
//! including during panic unwinding.

use std::{
    error::Error,
    time::{Duration, Instant},
};

use condor_tui::TerminalSession;
use crossterm::event::{self, Event};

use super::{handle_key, render};
use crate::app::App;

/// Draws frames and advances playback until quit or a terminal I/O error.
/// Time spent in the external editor does not count toward playback.
pub fn run_tui(mut app: App) -> Result<(), Box<dyn Error>> {
    let mut session = TerminalSession::enter()?;

    let mut last = Instant::now();
    loop {
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f64() * 1000.0;
        last = now;
        app.playback.tick(dt);

        session
            .terminal_mut()
            .draw(|frame| render(frame, &mut app))?;

        if event::poll(Duration::from_millis(33))?
            && let Event::Key(key) = event::read()?
            && handle_key(&mut app, key)
        {
            break;
        }
        if app.take_external_editor_request() {
            session.suspend()?;
            app.open_external_editor();
            session.resume()?;
            last = Instant::now();
        }
    }

    session.terminal_mut().show_cursor()?;
    Ok(())
}
