//! Named ANSI palette, severity tones, and chip/line helpers.
//!
//! Condor chrome uses stable ANSI colors so TestBackend color contracts stay
//! simple. Path Lab canvas heat stays on `Color::Rgb` in the tool, not here.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders};

/// Fixed palette for borders, titles, labels, keys, and selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CondorTuiPalette {
    /// Idle panel border.
    pub border: Color,
    /// Panel title text.
    pub title: Color,
    /// Dim labels in key/value strips.
    pub label: Color,
    /// Key hints in footers.
    pub key: Color,
    /// Focused selection background (lab lists/tables).
    pub selected_bg: Color,
    /// Focused selection foreground.
    pub selected_fg: Color,
    /// Unfocused selection background.
    pub inactive_selected_bg: Color,
    /// Unfocused selection foreground.
    pub inactive_selected_fg: Color,
}

/// Process-wide default palette for Condor lab tools.
pub const PALETTE: CondorTuiPalette = CondorTuiPalette {
    border: Color::DarkGray,
    title: Color::LightBlue,
    label: Color::DarkGray,
    key: Color::LightBlue,
    selected_bg: Color::Gray,
    selected_fg: Color::Black,
    inactive_selected_bg: Color::DarkGray,
    inactive_selected_fg: Color::White,
};

/// Semantic severity/role for status lines and value chips.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tone {
    /// Default body text.
    Neutral,
    /// Secondary / de-emphasized.
    Muted,
    /// Accent (dirty, soft notices).
    Accent,
    /// Runnable / ok (solver compatible).
    Success,
    /// Caution.
    Warning,
    /// Blocked / incompatible.
    Error,
    /// References / keys.
    Reference,
}

impl Tone {
    /// Maps tones to the shared named ANSI semantic colors.
    pub const fn color(self) -> Color {
        match self {
            Self::Neutral => Color::White,
            Self::Muted => Color::DarkGray,
            Self::Accent => Color::LightCyan,
            Self::Success => Color::LightGreen,
            Self::Warning => Color::LightYellow,
            Self::Error => Color::LightRed,
            Self::Reference => Color::LightBlue,
        }
    }
}

/// Operator-facing status text with a severity tone (render-boundary only).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StatusMessage {
    text: String,
    tone: Tone,
}

impl StatusMessage {
    /// Builds a status line payload.
    pub fn new(text: impl Into<String>, tone: Tone) -> Self {
        Self {
            text: text.into(),
            tone,
        }
    }

    /// Underlying text (tools may keep String status and only wrap at draw).
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Severity tone.
    pub fn tone(&self) -> Tone {
        self.tone
    }

    /// Styled line for a status bar.
    pub fn line(&self) -> Line<'static> {
        Line::from(value_span(self.text.clone(), self.tone.color()))
    }
}

/// Compact labeled value for header filter/summary strips.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Chip {
    label: &'static str,
    value: String,
    tone: Tone,
}

impl Chip {
    /// Builds a labeled chip.
    pub fn new(label: &'static str, value: impl Into<String>, tone: Tone) -> Self {
        Self {
            label,
            value: value.into(),
            tone,
        }
    }
}

/// Renders chips as `label value | label value`.
pub fn chip_line(chips: &[Chip]) -> Line<'static> {
    let mut spans = Vec::new();
    for (index, chip) in chips.iter().enumerate() {
        if index > 0 {
            spans.push(label_span(" | "));
        }
        spans.push(label_span(format!("{} ", chip.label)));
        spans.push(value_span(chip.value.clone(), chip.tone.color()));
    }
    Line::from(spans)
}

/// Dim label span using the shared palette.
pub fn label_span(label: impl Into<String>) -> Span<'static> {
    Span::styled(label.into(), Style::default().fg(PALETTE.label))
}

/// Emphasized value span with an explicit color.
pub fn value_span(value: impl Into<String>, color: Color) -> Span<'static> {
    Span::styled(value.into(), Style::default().fg(color))
}

/// Fixed horizontal spacer between key/value groups.
pub fn gap() -> Span<'static> {
    Span::raw("   ")
}

/// One padded label-plus-value line for detail panes.
pub fn kv_line(label: &'static str, value: impl Into<String>, color: Color) -> Line<'static> {
    Line::from(vec![
        label_span(format!("{label:<8}")),
        value_span(value, color),
    ])
}

/// Multiple label/value pairs joined with gaps on one line.
pub fn mixed_line(items: Vec<(&'static str, String, Color)>) -> Line<'static> {
    let mut spans = Vec::new();
    for (index, (label, value, color)) in items.into_iter().enumerate() {
        if index > 0 {
            spans.push(gap());
        }
        spans.push(label_span(format!("{label} ")));
        spans.push(value_span(value, color));
    }
    Line::from(spans)
}

/// Active list/table selection: black on a pale neutral background, bold.
///
/// Semantic state remains visible through dedicated markers rather than using
/// the selection background itself as success/error color.
pub fn selection_style() -> Style {
    Style::default()
        .fg(PALETTE.selected_fg)
        .bg(PALETTE.selected_bg)
        .add_modifier(Modifier::BOLD)
}

/// Unfocused list/table selection using the quieter inactive background.
pub fn inactive_selection_style() -> Style {
    Style::default()
        .fg(PALETTE.inactive_selected_fg)
        .bg(PALETTE.inactive_selected_bg)
}

/// Builds a titled panel whose focus is conveyed by weight, not a new color.
pub fn panel_block(title: impl Into<String>, focused: bool) -> Block<'static> {
    let mut style = Style::default().fg(PALETTE.border);
    let mut title_style = Style::default().fg(PALETTE.title);
    let mut block = Block::default().borders(Borders::ALL).title(title.into());
    if focused {
        style = style.add_modifier(Modifier::BOLD);
        title_style = title_style.add_modifier(Modifier::BOLD);
        block = block.border_type(BorderType::Thick);
    }
    block.border_style(style).title_style(title_style)
}

/// Style for a solver (or similar) name under a compatibility tone.
pub fn tone_name_style(tone: Tone, selected: bool) -> Style {
    let mut style = Style::default().fg(tone.color());
    if selected {
        style = style.add_modifier(Modifier::BOLD);
    }
    style
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

    #[test]
    fn semantic_tones_use_light_named_ansi_colors() {
        assert_eq!(Tone::Success.color(), Color::LightGreen);
        assert_eq!(Tone::Warning.color(), Color::LightYellow);
        assert_eq!(Tone::Error.color(), Color::LightRed);
    }

    #[test]
    fn selection_style_is_black_on_pale_neutral() {
        let style = selection_style();
        assert_eq!(style.fg, Some(Color::Black));
        assert_eq!(style.bg, Some(Color::Gray));
    }

    #[test]
    fn inactive_selection_has_a_distinct_neutral_background() {
        let style = inactive_selection_style();
        assert_eq!(style.fg, Some(Color::White));
        assert_eq!(style.bg, Some(Color::DarkGray));
        assert_ne!(style.bg, selection_style().bg);
    }

    #[test]
    fn focused_panel_uses_weight_for_focus() {
        let idle = panel_block("Map", false);
        let focused = panel_block("Map", true);
        let area = Rect::new(0, 0, 8, 3);
        let mut idle_buffer = Buffer::empty(area);
        let mut focused_buffer = Buffer::empty(area);
        idle.render(area, &mut idle_buffer);
        focused.render(area, &mut focused_buffer);

        assert_eq!(idle_buffer[(0, 0)].symbol(), "┌");
        assert_eq!(focused_buffer[(0, 0)].symbol(), "┏");
        assert!(!idle_buffer[(0, 0)].modifier.contains(Modifier::BOLD));
        assert!(focused_buffer[(0, 0)].modifier.contains(Modifier::BOLD));
        assert!(focused_buffer[(1, 0)].modifier.contains(Modifier::BOLD));
        assert_eq!(idle_buffer[(0, 0)].fg, focused_buffer[(0, 0)].fg);
    }
}
