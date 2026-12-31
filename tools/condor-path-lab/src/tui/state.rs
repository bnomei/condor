//! Interaction-only state for the Path Lab terminal UI.
//!
//! These types keep stable domain identities separate from transient list
//! positions. They do not perform document mutations or solver work.

use std::collections::BTreeSet;

use condor_tui::ListNav;

/// The Path Lab pane that receives navigation input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathFocus {
    /// The spatial level view.
    Canvas,
    /// The project and result tree.
    Browser,
    /// Details for the selected item.
    Detail,
    /// Returned-path playback.
    Timeline,
}

/// The domain presented by a picker overlay.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PickerKind {
    /// LDtk levels.
    Level,
    /// IntGrid terrain values.
    Terrain,
    /// Entity instances.
    Entity,
    /// Agent-to-goal assignments.
    Assignment,
    /// Authored case identifiers.
    Case,
    /// Public planar solvers.
    Solver,
    /// Agents represented in the latest result.
    ResultAgent,
    /// Goal entities.
    Goal,
}

/// Stable identity for a row in the Path Lab browser tree.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum BrowserNodeId {
    /// A root-level browser section.
    TopLevel(String),
    /// A category nested beneath a top-level section.
    Category(String),
    /// An LDtk level, identified by its iid.
    Level(String),
    /// An authored IntGrid value.
    TerrainValue(i32),
    /// An entity instance, identified by iid.
    Entity(String),
    /// A field definition belonging to an entity instance.
    Field { entity_iid: String, def_uid: i64 },
    /// A stable case identifier.
    Case(String),
    /// An assignment, identified by agent iid.
    Assignment(String),
    /// A solver registry identifier.
    Solver(String),
    /// The current result summary row.
    ResultSummary,
    /// A result agent, identified by agent iid.
    ResultAgent(String),
    /// The path returned for an Agent, keyed by that Agent's iid.
    ResultPath(String),
}

/// A single-line editor whose cursor counts Unicode scalar values, not
/// UTF-8 bytes or terminal columns.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LineEdit {
    text: String,
    cursor: usize,
}

impl LineEdit {
    /// Creates an editor with its cursor at the end of `text`.
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let cursor = text.chars().count();
        Self { text, cursor }
    }

    /// Returns the edited text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns the character cursor position.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Inserts a character at the cursor and advances it.
    pub fn insert(&mut self, character: char) {
        let byte = self.byte_at_cursor();
        self.text.insert(byte, character);
        self.cursor += 1;
    }

    /// Deletes the character immediately before the cursor.
    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.cursor -= 1;
        let start = self.byte_at_cursor();
        let end = self.text[start..]
            .chars()
            .next()
            .map_or(start, |character| start + character.len_utf8());
        self.text.replace_range(start..end, "");
    }

    /// Moves the cursor one character left.
    pub fn move_left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    /// Moves the cursor one character right.
    pub fn move_right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.text.chars().count());
    }

    /// Removes all text and returns the cursor to the start.
    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
    }

    fn byte_at_cursor(&self) -> usize {
        self.text
            .char_indices()
            .nth(self.cursor)
            .map_or(self.text.len(), |(byte, _)| byte)
    }
}

/// Draft editor for one LDtk field value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FieldEditState {
    /// Iid of the entity that owns the field.
    pub entity_iid: String,
    /// Authored field identifier.
    pub field_id: String,
    /// LDtk field type name.
    pub field_type: String,
    /// Whether the field accepts a null value.
    pub nullable: bool,
    /// Array element being edited for a point-array field.
    pub point_index: Option<usize>,
    /// Draft field text.
    pub edit: LineEdit,
}

/// Draft editor for one session-only IntGrid terrain mapping.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MappingEditState {
    /// Authored IntGrid value being mapped.
    pub value: i32,
    /// Draft terrain mapping text.
    pub edit: LineEdit,
}

/// Search text together with the committed value to restore on cancellation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchState {
    /// Query that was committed when editing began.
    pub original_query: String,
    /// Uncommitted query text.
    pub draft: LineEdit,
}

/// Draft picker selection and filter. Filtering can move the highlight
/// without applying the highlighted item to the session.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PickerState {
    /// Domain displayed by this picker.
    pub kind: PickerKind,
    /// Stable selected domain id, independent of filtered row position.
    pub selected_id: Option<String>,
    /// Committed filter query.
    pub query: String,
    /// Active filter draft, if filter editing is in progress.
    pub filter_edit: Option<SearchState>,
    /// Stable selection restored when the active filter edit is cancelled.
    pub filter_original_selected_id: Option<String>,
    /// Transient list viewport state.
    pub nav: ListNav,
}

impl PickerState {
    /// Creates an unfiltered picker with a one-row viewport.
    pub fn new(kind: PickerKind) -> Self {
        Self {
            kind,
            selected_id: None,
            query: String::new(),
            filter_edit: None,
            filter_original_selected_id: None,
            nav: ListNav::new(1),
        }
    }

    /// Starts editing a draft of the currently committed filter.
    pub fn start_filter_edit(&mut self) {
        self.filter_original_selected_id = self.selected_id.clone();
        self.filter_edit = Some(SearchState {
            original_query: self.query.clone(),
            draft: LineEdit::new(&self.query),
        });
    }

    /// Restores the query and selected id from the start of filtering.
    pub fn cancel_filter_edit(&mut self) {
        if let Some(edit) = self.filter_edit.take() {
            self.query = edit.original_query;
            self.selected_id = self.filter_original_selected_id.take();
        }
    }

    /// Commits the filter draft, returning whether an edit was active.
    pub fn commit_filter_edit(&mut self) -> bool {
        let Some(edit) = self.filter_edit.take() else {
            return false;
        };
        self.query = edit.draft.text().to_owned();
        self.filter_original_selected_id = None;
        true
    }
}

/// Modal interaction layered over the main Path Lab panes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Overlay {
    /// Scrollable binding reference.
    Help { scroll: usize },
    /// Domain value picker.
    Picker(PickerState),
    /// Browser search prompt.
    Search(SearchState),
    /// Colon-command prompt.
    Command(LineEdit),
    /// LDtk field value editor.
    FieldEdit(FieldEditState),
    /// Session terrain mapping editor.
    MappingEdit(MappingEditState),
}

/// Stable selection and viewport state for the project browser.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BrowserState {
    /// Selected node, which can remain selected while hidden by a filter.
    pub selected: Option<BrowserNodeId>,
    /// Stable identities of expanded tree nodes.
    pub expanded: BTreeSet<BrowserNodeId>,
    /// Committed browser filter.
    pub filter: String,
    /// Browser list viewport.
    pub nav: ListNav,
    /// Detail pane's vertical scroll offset.
    pub detail_scroll: usize,
    /// Agent iid whose returned path is selected.
    pub selected_path_agent: Option<String>,
    /// Returned path-step viewport.
    pub path_step_nav: ListNav,
}

impl Default for BrowserState {
    fn default() -> Self {
        let mut expanded: BTreeSet<_> = ["project", "document", "run", "results"]
            .into_iter()
            .map(|name| BrowserNodeId::TopLevel(name.to_owned()))
            .collect();
        expanded.extend(
            [
                "terrain",
                "entities",
                "cases",
                "assignments",
                "solvers",
                "settings",
            ]
            .into_iter()
            .map(|name| BrowserNodeId::Category(name.to_owned())),
        );
        Self {
            selected: None,
            expanded,
            filter: String::new(),
            nav: ListNav::new(1),
            detail_scroll: 0,
            selected_path_agent: None,
            path_step_nav: ListNav::new(1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BrowserNodeId, BrowserState, LineEdit, PickerKind, PickerState};

    #[test]
    fn line_edit_handles_multibyte_characters_by_character() {
        let mut edit = LineEdit::new("a界🙂");
        edit.move_left();
        edit.backspace();
        edit.insert('é');
        assert_eq!(edit.text(), "aé🙂");
        assert_eq!(edit.cursor(), 2);

        edit.move_right();
        edit.backspace();
        assert_eq!(edit.text(), "aé");
        edit.clear();
        assert_eq!(edit.text(), "");
        assert_eq!(edit.cursor(), 0);
    }

    #[test]
    fn picker_can_cancel_and_commit_filter_drafts() {
        let mut picker = PickerState::new(PickerKind::Solver);
        picker.query = "grid".to_owned();
        picker.start_filter_edit();
        picker.filter_edit.as_mut().unwrap().draft.insert('!');
        picker.cancel_filter_edit();
        assert_eq!(picker.query, "grid");

        picker.start_filter_edit();
        picker.filter_edit.as_mut().unwrap().draft.insert('!');
        assert!(picker.commit_filter_edit());
        assert_eq!(picker.query, "grid!");
        assert!(!picker.commit_filter_edit());
    }

    #[test]
    fn browser_expands_useful_top_level_sections_by_default() {
        let browser = BrowserState::default();
        for section in ["project", "document", "run", "results"] {
            assert!(
                browser
                    .expanded
                    .contains(&BrowserNodeId::TopLevel(section.to_owned()))
            );
        }
        for category in [
            "terrain",
            "entities",
            "cases",
            "assignments",
            "solvers",
            "settings",
        ] {
            assert!(
                browser
                    .expanded
                    .contains(&BrowserNodeId::Category(category.into()))
            );
        }
    }
}
