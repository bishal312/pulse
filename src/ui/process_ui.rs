use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Wrap},
};

use crate::app::App;

fn format_memory(bytes: u64) -> String {
    format!("{:.1} MiB", bytes as f64 / 1024.0 / 1024.0)
}

pub fn render(frame: &mut Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(2),
        Constraint::Min(5),
        Constraint::Length(3),
    ])
    .split(frame.area());

    // Header
    let header = Paragraph::new(" PULSE  /  PROCESS MANAGER ")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(header, areas[0]);

    // Search and sorting information
    let search_label = if app.is_searching {
        format!("Search: {}_", app.search_query)
    } else if app.search_query.is_empty() {
        "Search: Press / to filter".to_string()
    } else {
        format!("Filter: {}", app.search_query)
    };

    let info = Paragraph::new(format!(
        "Processes: {} | Sort: {} | {}",
        app.visible_process().len(),
        app.sort_by.label(),
        search_label
    ))
    .style(Style::default().fg(Color::Yellow));

    frame.render_widget(info, areas[1]);

    // Process table
    let processes = app.visible_process();

    let visible_row = areas[2].height.saturating_sub(2) as usize;
    let start = app.selected_index.saturating_sub(visible_row / 2);

    // let end = (start + visible_row).min(processes.len());

    let rows: Vec<Row> = processes
        .iter()
        .enumerate()
        .skip(start)
        .take(visible_row)
        .map(|(index, process)| {
            let row = Row::new(vec![
                Cell::from(process.pid.to_string()),
                Cell::from(process.name.clone()),
                Cell::from(format!("{:.1}%", process.cpu_usage)),
                Cell::from(format_memory(process.memory)),
            ]);

            if index == app.selected_index {
                row.style(
                    Style::default()
                        .bg(Color::DarkGray)
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                row
            }
        })
        .collect();

    let table_header = Row::new(vec!["PID", "PROCESS NAME", "CPU", "MEMORY"]).style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    );

    let table = Table::new(
        rows,
        [
            Constraint::Length(9),
            Constraint::Min(10),
            Constraint::Length(10),
            Constraint::Length(13),
        ],
    )
    .header(table_header)
    .block(
        Block::default()
            .title(" RUNNING PROCESSES ")
            .borders(Borders::ALL),
    )
    .column_spacing(1);

    frame.render_widget(table, areas[2]);

    // Footer and confirmation message
    let footer_text = if let Some(pid) = app.pending_kill_pid {
        format!("Terminate PID {pid}? Press Y to confirm or N / Esc to cancle.")
    } else if let Some(message) = &app.status_message {
        message.clone()
    } else {
        "Tab: Dashboard | Up/Down: Select | /: Search | s: Sort | k: Terminate | q: Quit"
            .to_string()
    };

    let footer = Paragraph::new(footer_text)
        .style(
            Style::default()
                .fg(if app.pending_kill_pid.is_some() {
                    Color::Red
                } else {
                    Color::Green
                })
                .add_modifier(Modifier::BOLD),
        )
        .wrap(Wrap { trim: true });

    frame.render_widget(
        footer.block(Block::default().borders(Borders::ALL)),
        areas[3],
    );
}
