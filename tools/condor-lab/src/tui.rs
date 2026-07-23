//! Full-screen terminal UI for Condor Lab.
//!
//! Takes over stdout with raw mode and an alternate screen. Layout: section
//! sidebar, row table, detail pane, and key-binding footer. Terminal state is
//! restored on normal exit or via the drop guard on error. Drawing is pure over
//! [`CondorLabApp`]; catalog data never reloads mid-session.

use std::{error::Error, io, time::Duration};

use crossterm::{
    cursor::Show,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, Borders, Cell, List, ListItem, ListState, Paragraph, Row, Table, TableState, Wrap,
    },
};

use super::{CondorLabApp, CondorLabRow};

/// Launches the read-only full-screen Condor lab UI.
///
/// The terminal is restored through a drop guard so raw mode and the alternate
/// screen are cleaned up even when drawing or event handling returns an error.
pub fn run_tui(mut app: CondorLabApp) -> Result<(), Box<dyn Error>> {
    let mut restore = TerminalRestore::new();
    let mut stdout = io::stdout();
    enable_raw_mode()?;
    restore.raw_mode = true;
    execute!(stdout, EnterAlternateScreen)?;
    restore.alternate_screen = true;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;
    run_tui_loop(&mut terminal, &mut app)?;
    terminal.show_cursor()?;

    Ok(())
}

fn run_tui_loop<B>(terminal: &mut Terminal<B>, app: &mut CondorLabApp) -> Result<(), Box<dyn Error>>
where
    B: Backend,
    B::Error: Error + 'static,
{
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

struct TerminalRestore {
    raw_mode: bool,
    alternate_screen: bool,
}

impl TerminalRestore {
    const fn new() -> Self {
        Self {
            raw_mode: false,
            alternate_screen: false,
        }
    }
}

impl Drop for TerminalRestore {
    fn drop(&mut self) {
        if self.raw_mode {
            let _ = disable_raw_mode();
        }
        if self.alternate_screen {
            let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
        }
    }
}

/// Applies a single keyboard event to the app state.
///
/// Returns true when the caller should quit the TUI.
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

/// Renders the full-screen Condor lab shell into the provided frame.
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
            ListItem::new(Line::from(vec![
                Span::raw(section.title()),
                Span::styled(
                    format!(" ({})", section.rows().len()),
                    Style::default().fg(Color::DarkGray),
                ),
            ]))
        })
        .collect::<Vec<_>>();

    let mut state = ListState::default();
    state.select(Some(app.selected_section_index()));

    let list = List::new(items)
        .block(Block::default().title("Sections").borders(Borders::ALL))
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");

    frame.render_stateful_widget(list, area, &mut state);
}

fn render_rows(frame: &mut Frame<'_>, area: Rect, app: &CondorLabApp) {
    let rows = app
        .selected_section()
        .map(|section| section.rows())
        .unwrap_or_default()
        .iter()
        .map(|row| {
            Row::new([
                Cell::from(row.title().to_owned()),
                Cell::from(row.summary().to_owned()),
                Cell::from(compact_metadata(row)),
            ])
        })
        .collect::<Vec<_>>();

    let mut state = TableState::default();
    if app.selected_row().is_some() {
        state.select(Some(app.selected_row_index()));
    }

    let selected_title = app
        .selected_section()
        .map_or("Rows", |section| section.title());
    let table = Table::new(
        rows,
        [
            Constraint::Percentage(28),
            Constraint::Percentage(36),
            Constraint::Percentage(36),
        ],
    )
    .header(
        Row::new(["Title", "Summary", "Metadata"]).style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(Block::default().title(selected_title).borders(Borders::ALL))
    .row_highlight_style(
        Style::default()
            .fg(Color::Black)
            .bg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )
    .highlight_symbol(">> ");

    frame.render_stateful_widget(table, area, &mut state);
}

fn render_detail(frame: &mut Frame<'_>, area: Rect, app: &CondorLabApp) {
    let lines = app
        .selected_row()
        .map(detail_lines)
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
