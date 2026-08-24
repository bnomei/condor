//! Shared Ratatui chrome for Condor lab tools.
//!
//! Path Lab and Condor Lab compose these helpers for tones, key footers, list
//! navigation state, terminal lifecycle, and text truncation. Domain data
//! (maps, solvers, catalogs) stays in the owning tool crates.

#![deny(missing_docs)]

/// Typed key-binding tables and footer line builders.
pub mod keymap;
/// Selection/scroll viewport helpers (kit API; tools keep their own indices).
pub mod nav;
/// Alternate-screen session with Drop restore and optional suspend/resume.
pub mod terminal;
/// Ellipsis truncation for inspector rows and titles.
pub mod text;
/// Named ANSI palette, severity tones, and selection styles.
pub mod theme;

pub use keymap::{KeyBinding, KeyCommand, KeyCommandScope, KeyMatch, footer_line, render_footer};
pub use nav::{FocusCycle, ListNav};
pub use terminal::TerminalSession;
pub use text::fit_width;
pub use theme::{
    Chip, PALETTE, StatusMessage, Tone, chip_line, gap, inactive_selection_style, kv_line,
    label_span, mixed_line, panel_block, selection_style, tone_name_style, value_span,
};
