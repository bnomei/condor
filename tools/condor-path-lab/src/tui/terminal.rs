//! Terminal raw-mode ownership and event loop.
//!
//! [`run_tui`] enters the alternate screen via [`condor_tui::TerminalSession`],
//! polls crossterm events, and restores the host terminal on exit or panic.

use std::{
    error::Error,
    time::{Duration, Instant},
};

use condor_tui::TerminalSession;
use crossterm::event::{self, Event};

use super::{handle_key, render};
use crate::app::App;

/// Runs the full-screen Path Lab UI until quit.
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
