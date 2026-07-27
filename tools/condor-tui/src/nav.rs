//! List selection/scroll state for viewport-addressed lists.
//!
//! Tools may keep domain indices (`SolverSession.selected`, lab section/row)
//! as source of truth and use [`ListNav`] only for scroll/view if needed.
//! This unit ships kit API + unit tests without requiring tool adoption.

use std::ops::Range;

/// Selection index, scroll offset, and page length for a single list viewport.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListNav {
    selected: usize,
    scroll_offset: usize,
    page_len: usize,
}

impl ListNav {
    /// Builds a nav with at least one visible row.
    pub fn new(page_len: usize) -> Self {
        Self {
            selected: 0,
            scroll_offset: 0,
            page_len: page_len.max(1),
        }
    }

    /// Current selection index.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// First visible row.
    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    /// Visible page length.
    pub fn page_len(&self) -> usize {
        self.page_len.max(1)
    }

    /// Inclusive-exclusive visible range over `item_count` items.
    pub fn visible_range(&self, item_count: usize) -> Range<usize> {
        let start = self.scroll_offset.min(item_count);
        let end = start.saturating_add(self.page_len()).min(item_count);
        start..end
    }

    /// Resets selection and scroll.
    pub fn reset(&mut self) {
        self.selected = 0;
        self.scroll_offset = 0;
    }

    /// Selects `index` clamped into `item_count`.
    pub fn select(&mut self, item_count: usize, index: usize) {
        if item_count == 0 {
            self.reset();
            return;
        }
        self.selected = index.min(item_count - 1);
        self.clamp(item_count);
    }

    /// Updates page length and re-clamps against zero items as empty.
    pub fn set_page_len(&mut self, page_len: usize) {
        self.page_len = page_len.max(1);
    }

    /// Keeps selection inside the viewport.
    pub fn clamp(&mut self, item_count: usize) {
        if item_count == 0 {
            self.reset();
            return;
        }
        self.selected = self.selected.min(item_count - 1);
        let page_len = self.page_len();
        self.scroll_offset = self.scroll_offset.min(item_count.saturating_sub(page_len));
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset + page_len {
            self.scroll_offset = self.selected + 1 - page_len;
        }
    }

    /// Moves selection by `delta` and keeps it visible.
    pub fn move_by(&mut self, item_count: usize, delta: isize) {
        if item_count == 0 {
            self.reset();
            return;
        }
        let next = if delta.is_negative() {
            self.selected.saturating_sub(delta.unsigned_abs())
        } else {
            self.selected.saturating_add(delta as usize)
        };
        self.selected = next.min(item_count - 1);
        self.clamp(item_count);
    }
}

#[cfg(test)]
mod tests {
    use super::ListNav;

    #[test]
    fn move_by_scrolls_to_keep_selection_visible() {
        let mut nav = ListNav::new(3);
        nav.move_by(10, 5);
        assert_eq!(nav.selected(), 5);
        assert_eq!(nav.visible_range(10), 3..6);
    }

    #[test]
    fn empty_list_resets() {
        let mut nav = ListNav::new(4);
        nav.select(5, 2);
        nav.move_by(0, 1);
        assert_eq!(nav.selected(), 0);
        assert_eq!(nav.scroll_offset(), 0);
    }
}
