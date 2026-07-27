//! Crossterm alternate-screen session lifecycle for Ratatui tools.
//!
//! Enter enables raw mode and the alternate screen (mouse capture off). Drop
//! restores the host terminal. Path Lab may [`TerminalSession::suspend`] for an
//! external editor and [`TerminalSession::resume`] afterward. Poll timeouts stay
//! app-owned.

use std::io::{self, Stdout};

use crossterm::{
    cursor::Show,
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

/// Owned Ratatui terminal plus restore-on-drop host terminal lifecycle.
pub struct TerminalSession {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    raw_mode: bool,
    alternate_screen: bool,
    /// True after a successful suspend until resume (or Drop restore).
    suspended: bool,
}

impl TerminalSession {
    /// Enters raw mode + alternate screen and builds a Crossterm backend terminal.
    ///
    /// On partial failure, completed steps are rolled back before returning Err.
    pub fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        if let Err(error) = execute!(io::stdout(), EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(error);
        }
        let terminal = match Terminal::new(CrosstermBackend::new(io::stdout())) {
            Ok(terminal) => terminal,
            Err(error) => {
                let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
                let _ = disable_raw_mode();
                return Err(error);
            }
        };
        let mut session = Self {
            terminal,
            raw_mode: true,
            alternate_screen: true,
            suspended: false,
        };
        let _ = session.terminal.clear();
        Ok(session)
    }

    /// Mutable access for draw / clear / show_cursor in the app loop.
    pub fn terminal_mut(&mut self) -> &mut Terminal<CrosstermBackend<Stdout>> {
        &mut self.terminal
    }

    /// Leaves alternate screen and raw mode so a child editor can own the TTY.
    ///
    /// Drop still restores if the process exits before [`Self::resume`].
    pub fn suspend(&mut self) -> io::Result<()> {
        if self.suspended {
            return Ok(());
        }
        disable_raw_mode()?;
        execute!(self.terminal.backend_mut(), LeaveAlternateScreen, Show)?;
        self.suspended = true;
        // Keep raw_mode/alternate_screen true so Drop can restore a hung path.
        Ok(())
    }

    /// Re-enters raw mode and alternate screen after an external editor exits.
    pub fn resume(&mut self) -> io::Result<()> {
        if !self.suspended {
            return Ok(());
        }
        enable_raw_mode()?;
        execute!(self.terminal.backend_mut(), EnterAlternateScreen)?;
        self.terminal.clear()?;
        self.suspended = false;
        Ok(())
    }

    fn restore(&mut self) {
        if self.suspended {
            // Host may already be cooked/main from suspend; best-effort re-sync
            // before the normal leave path so Drop always ends cooked+main.
            let _ = enable_raw_mode();
            let _ = execute!(io::stdout(), EnterAlternateScreen);
            self.suspended = false;
        }
        if self.alternate_screen {
            let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
            self.alternate_screen = false;
        }
        if self.raw_mode {
            let _ = disable_raw_mode();
            self.raw_mode = false;
        }
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        self.restore();
    }
}
