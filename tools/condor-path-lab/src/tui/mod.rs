//! Interactive Path Lab editor for LDtk levels and returned routes.
//!
//! [`run_tui`] owns the terminal session. [`handle_key`] and [`render()`] can
//! also drive the editor with a Ratatui test backend.

mod bindings;
mod browser;
mod input;
mod layout;
mod render;
pub mod state;
mod terminal;

pub use input::handle_key;
pub use render::render;
pub use terminal::run_tui;
