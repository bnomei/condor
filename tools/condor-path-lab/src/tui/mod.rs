//! Path Lab terminal UI: input, render, and terminal lifecycle.
//!
//! Routes overlays before focused-pane commands, paints the heat-tinted canvas
//! plus stable project/result browser, and owns the Ratatui alternate-screen
//! session. Domain mutation stays in the app/document layers.

/// Typed command metadata shared by dispatch, footer, and help.
mod bindings;
/// Stable project/result browser and picker projections.
mod browser;
/// Modal-first and focused-pane keyboard handlers.
mod input;
/// Responsive pane geometry.
mod layout;
/// Canvas / browser / detail / timeline frame composition.
mod render;
/// Stable interaction state for the redesigned Path Lab panes and overlays.
pub mod state;
/// Raw-mode alternate-screen lifecycle and event loop.
mod terminal;

pub use input::handle_key;
pub use render::render;
pub use terminal::run_tui;
