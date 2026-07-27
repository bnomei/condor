//! Path Lab terminal UI: input, render, and terminal lifecycle.
//!
//! Routes keys by [`crate::app::Mode`], paints the heat-tinted canvas plus
//! inspector chrome, and owns the Ratatui alternate-screen session. Domain
//! mutation stays in the app/document layers; this module only translates input
//! and draws the current session snapshot.

/// Mode-local keyboard handlers.
mod input;
/// Canvas / inspector / status frame composition.
mod render;
/// Raw-mode alternate-screen lifecycle and event loop.
mod terminal;

pub use input::handle_key;
pub use render::render;
pub use terminal::run_tui;
