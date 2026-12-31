//! Full-screen navigation and rendering over the Condor Lab catalog snapshot.
//! Only [`run_tui`] opens a terminal session; drawing and key handling use
//! the supplied [`CondorLabApp`] without reloading catalogs.

use std::{error::Error, time::Duration};

use condor_tui::{TerminalSession, selection_style};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, Borders, Cell, List, ListItem, ListState, Paragraph, Row, Table, TableState, Wrap,
    },
};

use super::{CondorLabApp, CondorLabRow};

/// Runs the read-only browser in raw mode on stdout's alternate screen.
///
/// [`TerminalSession`] attempts to restore the terminal on both quit and error.
///
/// # Errors
///
/// Propagates errors from terminal setup, drawing, event polling or reading,
/// and the final request to show the cursor.
pub fn run_tui(mut app: CondorLabApp) -> Result<(), Box<dyn Error>> {
    let mut session = TerminalSession::enter()?;
    run_tui_loop(session.terminal_mut(), &mut app)?;
    session.terminal_mut().show_cursor()?;
    Ok(())
}

fn run_tui_loop(
    terminal: &mut ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>,
    app: &mut CondorLabApp,
) -> Result<(), Box<dyn Error>> {
    loop {
        terminal.draw(|frame| render_tui(frame, app))?;

        if event::poll(Duration::from_millis(250))?
            && let Event::Key(key) = event::read()?
            && handle_tui_key(app, key)
        {
            return Ok(());
        }
    }
}

/// Navigates by key code on presses only, ignoring modifiers, repeats, and releases.
///
/// Returns `true` for `q` or Escape to request exit.
pub fn handle_tui_key(app: &mut CondorLabApp, key: KeyEvent) -> bool {
    if key.kind != KeyEventKind::Press {
        return false;
    }

    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => true,
        KeyCode::Up | KeyCode::Char('k') => {
            app.move_previous_row();
            false
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.move_next_row();
            false
        }
        KeyCode::Left | KeyCode::Char('h') => {
            app.move_previous_section();
            false
        }
        KeyCode::Right | KeyCode::Char('l') | KeyCode::Tab => {
            app.move_next_section();
            false
        }
        KeyCode::Home => {
            app.select_first_row();
            false
        }
        KeyCode::End => {
            app.select_last_row();
            false
        }
        _ => false,
    }
}

/// Draws the section list, row table, selected details, and keyboard hints.
pub fn render_tui(frame: &mut Frame<'_>, app: &CondorLabApp) {
    let area = frame.area();
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(8), Constraint::Length(3)])
        .split(area);

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(24), Constraint::Min(40)])
        .split(vertical[0]);

    let content = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(48), Constraint::Min(8)])
        .split(body[1]);

    render_sidebar(frame, body[0], app);
    render_rows(frame, content[0], app);
    render_detail(frame, content[1], app);
    render_footer(frame, vertical[1]);
}

fn render_sidebar(frame: &mut Frame<'_>, area: Rect, app: &CondorLabApp) {
    let items = app
        .model()
        .sections()
        .iter()
        .map(|section| {
            let mut label = Line::from(section.title());
            let count = format!(" ({})", section.rows().len());
            if label.width() + count.len() + 4 <= usize::from(area.width) {
                label.push_span(Span::styled(count, Style::default().fg(Color::DarkGray)));
            }
            ListItem::new(label)
        })
        .collect::<Vec<_>>();

    let mut state = ListState::default();
    state.select(Some(app.selected_section_index()));

    let list = List::new(items)
        .block(Block::default().title("Sections").borders(Borders::ALL))
        .highlight_style(selection_style())
        .highlight_symbol("> ");

    frame.render_stateful_widget(list, area, &mut state);
}

fn render_rows(frame: &mut Frame<'_>, area: Rect, app: &CondorLabApp) {
    let Some(section) = app.selected_section() else {
        return;
    };
    let surfaces = section.id() == "consumer-surfaces";
    let rows = section
        .rows()
        .iter()
        .map(|row| {
            let mut cells = vec![Cell::from(row.title()), Cell::from(row.summary())];
            if !surfaces {
                cells.push(Cell::from(compact_metadata(row)));
            }
            Row::new(cells)
        })
        .collect::<Vec<_>>();

    let mut state = TableState::default();
    if app.selected_row().is_some() {
        state.select(Some(app.selected_row_index()));
    }

    let selected_title = if surfaces {
        format!(
            "{} ({}/{})",
            section.title(),
            app.selected_row_index() + 1,
            section.rows().len()
        )
    } else {
        section.title().to_owned()
    };
    // Narrow consumer tables give the title all available space for packet IDs.
    // Example commands wrap in the detail pane instead.
    let widths: &[Constraint] = match (surfaces, area.width) {
        (true, 84..) => &[Constraint::Length(42), Constraint::Fill(1)],
        (true, _) => &[Constraint::Fill(1)],
        _ => &[
            Constraint::Percentage(28),
            Constraint::Percentage(36),
            Constraint::Percentage(36),
        ],
    };
    let table = Table::new(rows, widths)
        .header(
            Row::new(["Title", "Summary", "Metadata"]).style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .block(Block::default().title(selected_title).borders(Borders::ALL))
        .row_highlight_style(selection_style())
        .highlight_symbol(">> ");

    frame.render_stateful_widget(table, area, &mut state);
}

fn render_detail(frame: &mut Frame<'_>, area: Rect, app: &CondorLabApp) {
    let lines = app
        .selected_row()
        .map(|row| {
            if app
                .selected_section()
                .is_some_and(|s| s.id() == "consumer-surfaces")
            {
                let mut lines: Vec<_> = row.detail().text().lines().map(Line::from).collect();
                if let Some(title) = lines.first_mut() {
                    title.style = Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD);
                }
                lines
            } else {
                detail_lines(row)
            }
        })
        .unwrap_or_else(|| vec![Line::from("No row selected")]);

    let detail = Paragraph::new(lines)
        .block(Block::default().title("Details").borders(Borders::ALL))
        .wrap(Wrap { trim: false });

    frame.render_widget(detail, area);
}

fn render_footer(frame: &mut Frame<'_>, area: Rect) {
    let footer = Paragraph::new(Line::from(vec![
        Span::styled("Read-only", Style::default().fg(Color::Green)),
        Span::raw(" | q/Esc quit | j/k rows | h/l sections | Home/End row bounds"),
    ]))
    .block(Block::default().borders(Borders::ALL));

    frame.render_widget(footer, area);
}

fn compact_metadata(row: &CondorLabRow) -> String {
    let mut selected = Vec::new();
    for priority in [
        "status",
        "evidence",
        "command",
        "capture_target",
        "doc",
        "provenance",
        "gap_note",
    ] {
        if let Some((label, value)) = row.metadata().iter().find(|(label, _)| *label == priority) {
            selected.push((*label, value));
            if selected.len() == 3 {
                break;
            }
        }
    }

    for (label, value) in row.metadata() {
        if selected.len() == 3 {
            break;
        }
        if selected
            .iter()
            .any(|(selected_label, _)| selected_label == label)
        {
            continue;
        }
        selected.push((*label, value));
    }

    selected
        .iter()
        .map(|(label, value)| format!("{label}: {value}"))
        .collect::<Vec<_>>()
        .join(" | ")
}

fn detail_lines(row: &CondorLabRow) -> Vec<Line<'static>> {
    let mut lines = vec![
        Line::from(Span::styled(
            row.title().to_owned(),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("Summary: {}", row.summary())),
        Line::from(""),
    ];

    for detail_line in row.detail().text().lines() {
        lines.push(Line::from(detail_line.to_owned()));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Metadata",
        Style::default().add_modifier(Modifier::BOLD),
    )));

    for (label, value) in row.metadata() {
        lines.push(Line::from(vec![
            Span::styled(
                format!("{label}: "),
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Span::raw(value.to_owned()),
        ]));
    }

    lines
}
