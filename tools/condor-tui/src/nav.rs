//! Focus traversal for visible panes and scrolling for list viewports.
//! [`ListNav`] tracks positions, not item identities. After filtering or
//! reordering, the caller maps the selected item back to a row index.

use std::ops::Range;

/// Cycles focus through an ordered set of panes that are currently visible.
///
/// Updating visibility preserves the focused pane when possible. Otherwise,
/// focus moves to the first visible pane; an empty set has no current focus.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FocusCycle<T> {
    visible: Vec<T>,
    current: Option<usize>,
}

impl<T: Clone + Eq> FocusCycle<T> {
    /// Creates a focus cycle from panes in navigation order.
    pub fn new(visible: impl IntoIterator<Item = T>) -> Self {
        let mut cycle = Self {
            visible: Vec::new(),
            current: None,
        };
        cycle.set_visible(visible);
        cycle
    }

    /// Replaces the ordered visible panes, ignoring duplicate entries.
    pub fn set_visible(&mut self, visible: impl IntoIterator<Item = T>) {
        let focused = self.current().cloned();
        self.visible.clear();
        for pane in visible {
            if !self.visible.contains(&pane) {
                self.visible.push(pane);
            }
        }
        self.current = focused
            .and_then(|pane| self.visible.iter().position(|candidate| candidate == &pane))
            .or((!self.visible.is_empty()).then_some(0));
    }

    /// Returns the currently focused pane, if one is visible.
    pub fn current(&self) -> Option<&T> {
        self.current.and_then(|index| self.visible.get(index))
    }

    /// Focuses `pane` when it is currently visible.
    ///
    /// Returns whether the requested pane was found.
    pub fn focus(&mut self, pane: &T) -> bool {
        let Some(index) = self.visible.iter().position(|candidate| candidate == pane) else {
            return false;
        };
        self.current = Some(index);
        true
    }

    /// Advances focus, wrapping to the first visible pane.
    pub fn next_focus(&mut self) -> Option<&T> {
        self.current = self.current.map(|index| (index + 1) % self.visible.len());
        self.current()
    }

    /// Moves focus backward, wrapping to the last visible pane.
    pub fn previous_focus(&mut self) -> Option<&T> {
        self.current = self
            .current
            .map(|index| (index + self.visible.len() - 1) % self.visible.len());
        self.current()
    }

    /// Returns visible panes in focus traversal order.
    pub fn visible(&self) -> &[T] {
        &self.visible
    }
}

/// Selection index, scroll offset, and page length for a single list viewport.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListNav {
    selected: usize,
    scroll_offset: usize,
    page_len: usize,
}

impl ListNav {
    /// Starts at the top of the list with a page capacity of at least one row.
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

    /// Sets page capacity to at least one row without moving the viewport.
    /// Call [`Self::clamp`] or [`Self::select`] with the current item count
    /// to bring the selection back into view after resizing.
    pub fn set_page_len(&mut self, page_len: usize) {
        self.page_len = page_len.max(1);
    }

    /// Keeps the selection in bounds and visible, resetting both indices
    /// to zero for an empty list.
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

    /// Moves by `delta` without wrapping and scrolls to keep the selection visible.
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
    use super::{FocusCycle, ListNav};

    #[test]
    fn focus_cycle_preserves_visible_focus() {
        let mut focus = FocusCycle::new(['a', 'b', 'c']);
        focus.next_focus();
        focus.set_visible(['c', 'b']);
        assert_eq!(focus.current(), Some(&'b'));
        assert_eq!(focus.visible(), &['c', 'b']);
    }

    #[test]
    fn focus_cycle_clamps_to_first_after_focused_pane_is_hidden() {
        let mut focus = FocusCycle::new(['a', 'b', 'c']);
        focus.next_focus();
        focus.set_visible(['c', 'a']);
        assert_eq!(focus.current(), Some(&'c'));
    }

    #[test]
    fn focus_cycle_wraps_in_both_directions() {
        let mut focus = FocusCycle::new(['a', 'b', 'c']);
        assert_eq!(focus.previous_focus(), Some(&'c'));
        assert_eq!(focus.next_focus(), Some(&'a'));
    }

    #[test]
    fn focus_cycle_selects_a_visible_pane_by_identity() {
        let mut focus = FocusCycle::new(['a', 'b', 'c']);
        assert!(focus.focus(&'c'));
        assert_eq!(focus.current(), Some(&'c'));
        assert!(!focus.focus(&'x'));
        assert_eq!(focus.current(), Some(&'c'));
    }

    #[test]
    fn focus_cycle_safely_handles_empty_visibility() {
        let mut focus = FocusCycle::<char>::new([]);
        assert_eq!(focus.current(), None);
        assert_eq!(focus.next_focus(), None);
        assert_eq!(focus.previous_focus(), None);
        focus.set_visible(['a']);
        assert_eq!(focus.current(), Some(&'a'));
        focus.set_visible([]);
        assert_eq!(focus.current(), None);
    }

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
