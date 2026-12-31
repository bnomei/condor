//! Shared Ratatui chrome for Condor lab tools.
//!
//! Path Lab and Condor Lab compose these helpers for tones, key footers, list
//! navigation state, terminal lifecycle, and text truncation. Domain data
//! (maps, solvers, catalogs) stays in the owning tool crates.

#![deny(missing_docs)]

pub mod keymap;
pub mod nav;
pub mod terminal;
pub mod text;
pub mod theme;

pub use keymap::{KeyBinding, KeyCommand, KeyCommandScope, KeyMatch, footer_line, render_footer};
pub use nav::{FocusCycle, ListNav};
pub use terminal::TerminalSession;
pub use text::fit_width;
pub use theme::{
    Chip, PALETTE, StatusMessage, Tone, chip_line, gap, inactive_selection_style, kv_line,
    label_span, mixed_line, panel_block, selection_style, tone_name_style, value_span,
};
