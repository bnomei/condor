//! Named ANSI palette, severity tones, and chip/line helpers.
//!
//! Condor chrome uses stable ANSI colors so TestBackend color contracts stay
//! simple. Path Lab canvas heat stays on `Color::Rgb` in the tool, not here.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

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
}

/// Process-wide default palette for Condor lab tools.
pub const PALETTE: CondorTuiPalette = CondorTuiPalette {
    border: Color::DarkGray,
    title: Color::Yellow,
    label: Color::DarkGray,
    key: Color::LightBlue,
    selected_bg: Color::Cyan,
    selected_fg: Color::Black,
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
    /// Maps tone to Condor chrome colors (Green/Red contracts for Success/Error).
    pub const fn color(self) -> Color {
        match self {
            Self::Neutral => Color::White,
            Self::Muted => Color::DarkGray,
            Self::Accent => Color::LightCyan,
            Self::Success => Color::Green,
            Self::Warning => Color::LightYellow,
            Self::Error => Color::Red,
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

/// Lab list/table selection: black on cyan, bold.
///
/// Path Lab solver rows must not use this over Green/Red compatibility colors;
/// use a mark/`BOLD` only for selection there.
pub fn selection_style() -> Style {
    Style::default()
        .fg(PALETTE.selected_fg)
        .bg(PALETTE.selected_bg)
        .add_modifier(Modifier::BOLD)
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

    #[test]
    fn success_and_error_map_to_path_lab_color_contract() {
        assert_eq!(Tone::Success.color(), Color::Green);
        assert_eq!(Tone::Error.color(), Color::Red);
    }

    #[test]
    fn selection_style_is_black_on_cyan() {
        let style = selection_style();
        assert_eq!(style.fg, Some(Color::Black));
        assert_eq!(style.bg, Some(Color::Cyan));
    }
}
