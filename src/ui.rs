use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(frame.area());

    // Header
    let header = Paragraph::new("PULSE | TERMINAL SYSTEM MONITOR")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(header, areas[0]);

    // Main dashboard
    let columns = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(areas[1]);

    let cpu = Paragraph::new("CPU\n\nWaiting for system metrics...")
        .block(Block::default().borders(Borders::ALL).title(" CPU "));

    let memory = Paragraph::new("MEMORY\n\nWaiting for system matrics...")
        .block(Block::default().borders(Borders::ALL).title(" MEMORY "));

    frame.render_widget(cpu, columns[0]);
    frame.render_widget(memory, columns[1]);

    // Footer
    let footer = Paragraph::new(format!(" q: quite | Refresh ticks: {}", app.tick_count))
        .style(Style::default().fg(Color::Yellow));

    frame.render_widget(footer, areas[2]);
}
