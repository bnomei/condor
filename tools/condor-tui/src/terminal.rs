//! Crossterm raw mode and alternate-screen management for Ratatui.
//! Each tool owns its event loop and polling interval.

use std::io::{self, Stdout};

use crossterm::{
    cursor::Show,
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

/// Guards the stdout terminal while a full-screen UI is active.
///
/// Dropping the session attempts to leave the alternate screen, show the
/// cursor, and disable raw mode. Cleanup errors are ignored. Path Lab can
/// temporarily yield the terminal to an editor with [`Self::suspend`].
pub struct TerminalSession {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    // These flags track cleanup obligations, not the terminal state during suspension.
    raw_mode: bool,
    alternate_screen: bool,
    suspended: bool,
}

impl TerminalSession {
    /// Enters raw mode and the alternate screen without enabling mouse capture.
    ///
    /// # Errors
    ///
    /// Returns the original setup error after attempting to undo completed
    /// steps. Failure to clear the initial screen does not prevent entry.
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

    /// Borrows the terminal for drawing while the session is active.
    pub fn terminal_mut(&mut self) -> &mut Terminal<CrosstermBackend<Stdout>> {
        &mut self.terminal
    }

    /// Yields the main screen and normal input mode to a child editor.
    /// Repeated calls while suspended have no effect.
    ///
    /// # Errors
    ///
    /// If disabling raw mode, leaving the alternate screen, or showing the
    /// cursor fails, the session is not marked suspended. Drop it for cleanup
    /// rather than calling [`Self::resume`].
    pub fn suspend(&mut self) -> io::Result<()> {
        if self.suspended {
            return Ok(());
        }
        disable_raw_mode()?;
        execute!(self.terminal.backend_mut(), LeaveAlternateScreen, Show)?;
        self.suspended = true;
        Ok(())
    }

    /// Reclaims the terminal after the editor exits. Does nothing if active.
    ///
    /// # Errors
    ///
    /// If entering raw mode, switching screens, or clearing fails, the
    /// session stays marked suspended even if some steps succeeded.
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
            // A failed resume can leave either mode active. Try to re-enter
            // both before using the same cleanup path as an active session.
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
