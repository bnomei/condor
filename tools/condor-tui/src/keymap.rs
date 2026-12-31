//! Typed key-binding tables shared by footers and command dispatch.
//!
//! Both visible and hidden bindings participate in dispatch. Only visible
//! bindings supply labels, so a single hint can describe several keys.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::theme::{PALETTE, label_span, value_span};

/// Scope tag for help grouping.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyCommandScope {
    /// Normal (non-modal) commands.
    Normal,
}

/// Human-facing command metadata shown in footers and help overlays.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyCommand {
    id: &'static str,
    label: &'static str,
    keys: &'static str,
    scope: KeyCommandScope,
}

impl KeyCommand {
    /// Builds scoped command metadata.
    pub const fn scoped(
        id: &'static str,
        label: &'static str,
        keys: &'static str,
        scope: KeyCommandScope,
    ) -> Self {
        Self {
            id,
            label,
            keys,
            scope,
        }
    }

    /// Stable command id.
    pub const fn id(&self) -> &'static str {
        self.id
    }

    /// Operator-facing label.
    pub const fn label(&self) -> &'static str {
        self.label
    }

    /// Key hint for display only; [`KeyMatch`] determines which events match.
    pub const fn keys(&self) -> &'static str {
        self.keys
    }

    /// Help scope.
    pub const fn scope(&self) -> KeyCommandScope {
        self.scope
    }
}

/// Matches key codes, modifiers, and event kinds for command dispatch.
///
/// Plain bindings accept no modifiers, except that character codes also
/// accept Shift alone. Character matching is case-sensitive. No binding
/// matches a release.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyMatch {
    /// Plain press or repeat.
    Code(KeyCode),
    /// Plain press without repeats.
    Press(KeyCode),
    /// Press or repeat with the exact modifier set.
    ModifiedCode(KeyCode, KeyModifiers),
    /// Press only with the exact modifier set.
    ModifiedPress(KeyCode, KeyModifiers),
}

impl KeyMatch {
    fn matches(self, key: KeyEvent) -> bool {
        match self {
            Self::Code(code) => {
                key.code == code
                    && plain_modifiers(key)
                    && matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat)
            }
            Self::Press(code) => {
                key.code == code && plain_modifiers(key) && key.kind == KeyEventKind::Press
            }
            Self::ModifiedCode(code, modifiers) => {
                key.code == code
                    && key.modifiers == modifiers
                    && matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat)
            }
            Self::ModifiedPress(code, modifiers) => {
                key.code == code && key.modifiers == modifiers && key.kind == KeyEventKind::Press
            }
        }
    }
}

fn plain_modifiers(key: KeyEvent) -> bool {
    key.modifiers.is_empty()
        || matches!(key.code, KeyCode::Char(_)) && key.modifiers == KeyModifiers::SHIFT
}

/// Maps a UI command variant to a key matcher and optional footer metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyBinding<C> {
    command: C,
    key_match: KeyMatch,
    metadata: Option<KeyCommand>,
}

impl<C: Copy> KeyBinding<C> {
    /// Visible binding with footer metadata.
    pub const fn visible(
        command: C,
        id: &'static str,
        label: &'static str,
        keys: &'static str,
        key_match: KeyMatch,
    ) -> Self {
        Self {
            command,
            key_match,
            metadata: Some(KeyCommand::scoped(id, label, keys, KeyCommandScope::Normal)),
        }
    }

    /// Binds a command without adding a footer entry.
    pub const fn hidden(command: C, key_match: KeyMatch) -> Self {
        Self {
            command,
            key_match,
            metadata: None,
        }
    }

    /// Returns the command of the first matching binding in table order.
    pub fn command_for(bindings: &[Self], key: KeyEvent) -> Option<C> {
        bindings
            .iter()
            .find(|binding| binding.key_match.matches(key))
            .map(|binding| binding.command)
    }

    /// Visible command metadata only.
    pub fn visible_commands(bindings: &[Self]) -> impl Iterator<Item = &KeyCommand> {
        bindings
            .iter()
            .filter_map(|binding| binding.metadata.as_ref())
    }
}

fn command_line<'a>(keys: impl Iterator<Item = &'a KeyCommand>) -> Line<'static> {
    let mut spans = Vec::new();
    for (index, key) in keys.enumerate() {
        if index > 0 {
            spans.push(label_span("  "));
        }
        spans.push(label_span(format!("{} ", key.label())));
        spans.push(value_span(key.keys(), PALETTE.key));
    }
    Line::from(spans)
}

/// Footer line built from visible binding metadata only.
pub fn footer_line<C: Copy>(bindings: &[KeyBinding<C>]) -> Line<'static> {
    command_line(KeyBinding::visible_commands(bindings))
}

/// Renders a bordered footer from visible bindings.
pub fn render_footer<C: Copy>(frame: &mut Frame<'_>, area: Rect, bindings: &[KeyBinding<C>]) {
    frame.render_widget(
        Paragraph::new(footer_line(bindings)).block(Block::default().borders(Borders::ALL)),
        area,
    );
}

/// Renders a caller-supplied line with the same border as [`render_footer`].
pub fn render_footer_line(frame: &mut Frame<'_>, area: Rect, line: Line<'static>) {
    frame.render_widget(
        Paragraph::new(line).block(Block::default().borders(Borders::ALL)),
        area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Demo {
        Quit,
        Down,
    }

    const BINDINGS: &[KeyBinding<Demo>] = &[
        KeyBinding::visible(
            Demo::Quit,
            "quit",
            "Quit",
            "q",
            KeyMatch::Press(KeyCode::Char('q')),
        ),
        KeyBinding::visible(
            Demo::Down,
            "down",
            "Down",
            "j",
            KeyMatch::Code(KeyCode::Char('j')),
        ),
        KeyBinding::hidden(Demo::Down, KeyMatch::Code(KeyCode::Down)),
    ];

    #[test]
    fn visible_commands_skip_hidden_aliases() {
        let labels: Vec<_> = KeyBinding::visible_commands(BINDINGS)
            .map(KeyCommand::label)
            .collect();
        assert_eq!(labels, ["Quit", "Down"]);
    }

    #[test]
    fn press_only_ignores_repeat() {
        let press = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
        assert_eq!(KeyBinding::command_for(BINDINGS, press), Some(Demo::Quit));
        let mut repeat = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
        repeat.kind = KeyEventKind::Repeat;
        assert_eq!(KeyBinding::command_for(BINDINGS, repeat), None);
    }

    #[test]
    fn plain_and_modified_bindings_do_not_overlap() {
        const MODIFIED: &[KeyBinding<Demo>] = &[
            KeyBinding::visible(
                Demo::Quit,
                "quit",
                "Quit",
                "q",
                KeyMatch::Press(KeyCode::Char('q')),
            ),
            KeyBinding::visible(
                Demo::Down,
                "control-down",
                "Control down",
                "Ctrl-j",
                KeyMatch::ModifiedCode(KeyCode::Char('j'), KeyModifiers::CONTROL),
            ),
        ];
        let control_q = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL);
        assert_eq!(KeyBinding::command_for(MODIFIED, control_q), None);
        let control_j = KeyEvent::new(KeyCode::Char('j'), KeyModifiers::CONTROL);
        assert_eq!(
            KeyBinding::command_for(MODIFIED, control_j),
            Some(Demo::Down)
        );
    }
}
