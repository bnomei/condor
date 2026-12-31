//! Responsive Path Lab pane geometry and keyboard focus order.

use ratatui::layout::{Constraint, Direction, Layout, Rect};

use super::state::PathFocus;

/// Rectangles and focus order derived from one terminal size calculation.
#[derive(Clone, Debug)]
pub(crate) struct PathLayout {
    pub title: Rect,
    pub canvas: Option<Rect>,
    pub browser: Option<Rect>,
    pub detail: Option<Rect>,
    pub timeline: Option<Rect>,
    pub footer: Option<Rect>,
    pub status: Rect,
    pub available_focus: Vec<PathFocus>,
    pub compact: bool,
}

/// Compact layouts keep the other panes in the focus cycle even when only
/// the focused pane occupies the body. A loaded timeline adds a focus stop.
pub(crate) fn path_layout(
    area: Rect,
    requested_focus: PathFocus,
    timeline_available: bool,
) -> PathLayout {
    let title_height = if area.height >= 8 { 3 } else { 1 };
    let footer_height = u16::from(area.height >= 12 && area.width >= 60) * 3;
    let status_height = u16::from(area.height >= 3);
    let compact_without_timeline = area.width < 70
        || area
            .height
            .saturating_sub(title_height + footer_height + status_height)
            < 10;
    let timeline_as_body =
        compact_without_timeline && timeline_available && requested_focus == PathFocus::Timeline;
    let timeline_height =
        u16::from(timeline_available && area.height >= 10 && !timeline_as_body) * 4;
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(title_height.min(area.height)),
            Constraint::Min(1),
            Constraint::Length(timeline_height),
            Constraint::Length(footer_height),
            Constraint::Length(status_height),
        ])
        .split(area);
    let body = vertical[1];
    let compact = area.width < 70 || body.height < 10;
    let mut available_focus = vec![PathFocus::Canvas, PathFocus::Browser, PathFocus::Detail];
    if timeline_available {
        available_focus.push(PathFocus::Timeline);
    }

    let (canvas, browser, detail) = if compact {
        match requested_focus {
            PathFocus::Canvas => (Some(body), None, None),
            PathFocus::Browser => (None, Some(body), None),
            PathFocus::Detail => (None, None, Some(body)),
            PathFocus::Timeline if timeline_available => (None, None, None),
            PathFocus::Timeline => (Some(body), None, None),
        }
    } else {
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(56), Constraint::Percentage(44)])
            .split(body);
        let right = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(54), Constraint::Percentage(46)])
            .split(columns[1]);
        (Some(columns[0]), Some(right[0]), Some(right[1]))
    };

    PathLayout {
        title: vertical[0],
        canvas,
        browser,
        detail,
        timeline: if compact && requested_focus == PathFocus::Timeline && timeline_available {
            Some(body)
        } else {
            (timeline_height > 0).then_some(vertical[2])
        },
        footer: (footer_height > 0).then_some(vertical[3]),
        status: vertical[4],
        available_focus,
        compact,
    }
}

/// Centers the overlay or uses the full terminal below 50 columns or 12 rows.
pub(crate) fn modal_rect(area: Rect) -> Rect {
    if area.width < 50 || area.height < 12 {
        return area;
    }
    let width = (area.width * 3 / 5).max(20).min(area.width);
    let height = (area.height * 3 / 5).max(6).min(area.height);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_layout_renders_only_requested_pane_but_keeps_pages_reachable() {
        let layout = path_layout(Rect::new(0, 0, 40, 10), PathFocus::Browser, true);
        assert!(layout.compact);
        assert!(layout.browser.is_some());
        assert!(layout.canvas.is_none());
        assert_eq!(layout.available_focus.len(), 4);
    }

    #[test]
    fn compact_timeline_uses_the_body_instead_of_a_short_strip() {
        let layout = path_layout(Rect::new(0, 0, 40, 10), PathFocus::Timeline, true);
        assert!(layout.compact);
        assert!(layout.canvas.is_none() && layout.browser.is_none() && layout.detail.is_none());
        assert_eq!(layout.timeline.map(|area| area.height), Some(6));
    }

    #[test]
    fn full_layout_exposes_all_primary_panes() {
        let layout = path_layout(Rect::new(0, 0, 120, 40), PathFocus::Canvas, false);
        assert!(!layout.compact);
        assert!(layout.canvas.is_some() && layout.browser.is_some() && layout.detail.is_some());
    }
}
