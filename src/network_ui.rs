use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    symbols::Marker,
    widgets::{Axis, Block, Borders, Cell, Chart, Dataset, GraphType, Paragraph, Row, Table},
};

use crate::app::App;

fn format_speed(bytes_per_second: f64) -> String {
    if bytes_per_second >= 1024.0 * 1024.0 {
        format!("{:.2}MiB/s", bytes_per_second / 1024.0 * 1024.0)
    } else if bytes_per_second >= 1024.0 {
        format!("{:.2}KiB/s", bytes_per_second / 1024.0)
    } else {
        format!("{bytes_per_second:.0} B/s")
    }
}

fn format_bytes(bytes: f64) -> String {
    const GI_B: f64 = 1024.0 * 1024.0 * 1024.0;

    format!("{:.2} GiB", bytes / GI_B)
}

pub fn render(frame: &mut Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(5),
        Constraint::Percentage(45),
        Constraint::Min(5),
        Constraint::Length(5),
    ])
    .split(frame.area());

    // Header
    let header = Paragraph::new(" PULSE  /  NETWORK MONITOR ")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(header, areas[0]);

    // Download and upload summary
    let summary = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(areas[1]);

    let download = Paragraph::new(format!(
        "DOWNLOAD\n{}",
        format_speed(app.monitor.download_speed)
    ))
    .style(Style::default().fg(Color::Green))
    .block(Block::default().title(" INCOMING ").borders(Borders::ALL));

    let upload = Paragraph::new(format!(
        "UPLOAD'n{}",
        format_speed(app.monitor.upload_speed)
    ))
    .style(Style::default().fg(Color::Cyan))
    .block(Block::default().title(" OUTGOING ").borders(Borders::ALL));

    frame.render_widget(download, summary[0]);
    frame.render_widget(upload, summary[1]);

    
}
