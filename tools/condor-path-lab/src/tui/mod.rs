//! Path Lab terminal UI: input, render, terminal guard.

mod input;
mod render;
mod terminal;

pub use input::handle_key;
pub use render::render;
pub use terminal::run_tui;
