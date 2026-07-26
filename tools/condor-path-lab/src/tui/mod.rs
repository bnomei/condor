//! Path Lab terminal UI: input, render, terminal guard.

/// Mode-local keyboard handlers.
mod input;
/// Canvas / inspector / status frame composition.
mod render;
/// Raw-mode alternate-screen lifecycle and event loop.
mod terminal;

pub use input::handle_key;
pub use render::render;
pub use terminal::run_tui;
