//! Section and row navigation independent of terminal input and rendering.

use super::{CondorLabDetail, CondorLabModel, CondorLabRow, CondorLabSection};

/// Owns the read-only catalog snapshot and its current selection.
///
/// Navigation stops at the ends of each list. Changing sections preserves
/// the row index when possible and clamps it to the last row otherwise.
/// An empty section has index zero for the row but no selected row or detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CondorLabApp {
    model: CondorLabModel,
    selected_section: usize,
    selected_row: usize,
}

impl CondorLabApp {
    /// Starts at row zero of the first section.
    #[must_use]
    pub fn new(model: CondorLabModel) -> Self {
        Self {
            model,
            selected_section: 0,
            selected_row: 0,
        }
    }

    /// Returns the underlying read-only model.
    #[must_use]
    pub const fn model(&self) -> &CondorLabModel {
        &self.model
    }

    /// Returns the selected section index.
    #[must_use]
    pub const fn selected_section_index(&self) -> usize {
        self.selected_section
    }

    /// Returns the selected row index within the selected section.
    #[must_use]
    pub const fn selected_row_index(&self) -> usize {
        self.selected_row
    }

    /// Returns the currently selected section.
    #[must_use]
    pub fn selected_section(&self) -> Option<&CondorLabSection> {
        self.model.sections().get(self.selected_section)
    }

    /// Returns the currently selected row.
    #[must_use]
    pub fn selected_row(&self) -> Option<&CondorLabRow> {
        self.selected_section()
            .and_then(|section| section.rows().get(self.selected_row))
    }

    /// Returns the detail synchronized to the current row selection.
    #[must_use]
    pub fn selected_detail(&self) -> Option<&CondorLabDetail> {
        self.selected_row().map(CondorLabRow::detail)
    }

    /// Moves to the preceding section, if any.
    pub fn move_previous_section(&mut self) {
        if self.selected_section > 0 {
            self.selected_section -= 1;
            self.clamp_row();
        }
    }

    /// Moves to the following section, if any.
    pub fn move_next_section(&mut self) {
        if self.selected_section + 1 < self.model.sections().len() {
            self.selected_section += 1;
            self.clamp_row();
        }
    }

    /// Moves selection to the previous row in the selected section.
    pub fn move_previous_row(&mut self) {
        if self.selected_row > 0 {
            self.selected_row -= 1;
        }
    }

    /// Moves selection to the next row in the selected section.
    pub fn move_next_row(&mut self) {
        if let Some(section) = self.selected_section() {
            let row_count = section.rows().len();
            if self.selected_row + 1 < row_count {
                self.selected_row += 1;
            }
        }
    }

    /// Selects the first row in the current section.
    pub fn select_first_row(&mut self) {
        self.selected_row = 0;
    }

    /// Selects the last row in the current section.
    pub fn select_last_row(&mut self) {
        if let Some(section) = self.selected_section() {
            self.selected_row = section.rows().len().saturating_sub(1);
        }
    }

    fn clamp_row(&mut self) {
        if let Some(section) = self.selected_section() {
            self.selected_row = self
                .selected_row
                .min(section.rows().len().saturating_sub(1));
        } else {
            self.selected_row = 0;
        }
    }
}
