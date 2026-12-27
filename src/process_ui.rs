use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Wrap},
};

use crate::app::App;

fn fromat_memory(bytes: u64) -> String {
    format!("{:.1} MiB", bytes as f64 / 1024.0 / 1024.0)
}

pub fn render(frame: &mut Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(2),
        Constraint::Min(5),
        Constraint::Length(2),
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

    

}
