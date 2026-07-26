//! Terminal raw-mode ownership and event loop.
//!
//! [`run_tui`] enters the alternate screen, polls crossterm events, and restores
//! the host terminal on exit or panic via a drop guard.

use std::{
    error::Error,
    io,
    time::{Duration, Instant},
};

use crossterm::{
    cursor::Show,
    event::{self, Event},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use super::{handle_key, render};
use crate::app::App;

/// Runs the full-screen Path Lab UI until quit.
pub fn run_tui(mut app: App) -> Result<(), Box<dyn Error>> {
    let mut restore = TerminalRestore::new();
    let mut stdout = io::stdout();
    enable_raw_mode()?;
    restore.raw_mode = true;
    execute!(stdout, EnterAlternateScreen)?;
    restore.alternate_screen = true;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let mut last = Instant::now();
    loop {
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f64() * 1000.0;
        last = now;
        app.playback.tick(dt);

        terminal.draw(|frame| render(frame, &app))?;

        if event::poll(Duration::from_millis(33))?
            && let Event::Key(key) = event::read()?
            && handle_key(&mut app, key)
        {
            break;
        }
        if app.take_external_editor_request() {
            suspend_for_external_editor(&mut terminal, &mut app)?;
            last = Instant::now();
        }
    }

    terminal.show_cursor()?;
    Ok(())
}

/// The app owns LDtk reload; the terminal owner alone may release and regain TTY state.
fn suspend_for_external_editor(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<(), Box<dyn Error>> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, Show)?;

    app.open_external_editor();

    let resume_result = (|| -> io::Result<()> {
        enable_raw_mode()?;
        execute!(terminal.backend_mut(), EnterAlternateScreen)?;
        terminal.clear()?;
        Ok(())
    })();

    if let Err(error) = resume_result {
        return Err(error.into());
    }
    Ok(())
}

struct TerminalRestore {
    raw_mode: bool,
    alternate_screen: bool,
}

impl TerminalRestore {
    const fn new() -> Self {
        Self {
            raw_mode: false,
            alternate_screen: false,
        }
    }
}

impl Drop for TerminalRestore {
    fn drop(&mut self) {
        if self.raw_mode {
            let _ = disable_raw_mode();
        }
        if self.alternate_screen {
            let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
        }
    }
}
