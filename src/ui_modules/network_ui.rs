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

fn format_bytes(bytes: u64) -> String {
    const GI_B: f64 = 1024.0 * 1024.0 * 1024.0;

    format!("{:.2} GiB", bytes as f64 / GI_B)
}

fn format_transfer(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.2} MiB", bytes as f64 / 1024.0 / 1024.0)
    } else if bytes >= 1024 {
        format!("{:.2} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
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
        "UPLOADING\n{}",
        format_speed(app.monitor.upload_speed)
    ))
    .style(Style::default().fg(Color::Cyan))
    .block(Block::default().title(" OUTGOING ").borders(Borders::ALL));

    frame.render_widget(download, summary[0]);
    frame.render_widget(upload, summary[1]);

    // Network History
    let download_points: Vec<(f64, f64)> = app
        .network_history
        .iter()
        .enumerate()
        .map(|(index, (download, _))| (index as f64, *download / 1024.0))
        .collect();

    let upload_points: Vec<(f64, f64)> = app
        .network_history
        .iter()
        .enumerate()
        .map(|(index, (_, upload))| (index as f64, *upload / 1024.0))
        .collect();

    let max_speed = app
        .network_history
        .iter()
        .flat_map(|(download, upload)| [*download, *upload])
        .fold(1024.0_f64, f64::max)
        / 1024.0;

    let download_dataset = Dataset::default()
        .name("Download")
        .marker(Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(Color::Green))
        .data(&download_points);

    let upload_dataset = Dataset::default()
        .name("Download")
        .marker(Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(Color::Green))
        .data(&upload_points);

    let chart = Chart::new(vec![download_dataset, upload_dataset])
        .block(
            Block::default()
                .title(" NETWORK TRAFFIC / KiB PER SECOND ")
                .borders(Borders::ALL),
        )
        .x_axis(
            Axis::default()
                .bounds([0.0, 59.0])
                .labels(["0s", "30s", "60s"]),
        )
        .y_axis(
            Axis::default()
                .bounds([0.0, max_speed.max(1.0)])
                .labels(["0", "Traffic", "Max"]),
        );

    frame.render_widget(chart, areas[2]);

    // Network Interfaces
    let rows: Vec<Row> = app
        .monitor
        .network_info
        .iter()
        .map(|network| {
            Row::new(vec![
                Cell::from(network.name.clone()),
                Cell::from(format_transfer(network.received_bytes)),
                Cell::from(format_transfer(network.transmitted_bytes)),
                Cell::from(format_bytes(network.total_received)),
                Cell::from(format_bytes(network.total_transmitted)),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Min(12),
            Constraint::Length(13),
            Constraint::Length(13),
            Constraint::Length(14),
            Constraint::Length(14),
        ],
    )
    .header(
        Row::new(vec![
            "INTERFACE",
            "RX / REFRESH",
            "TX / REFRESH",
            "TOTAL RX",
            "TOTAL TX",
        ])
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(" NETWORK INTERFACES ")
            .borders(Borders::ALL),
    )
    .column_spacing(1);

    frame.render_widget(table, areas[3]);

    // Footer
    let footer = Paragraph::new(format!(
        " Interfaces: {} | History: {} samples | Esc: Dashboard | q: Quit ",
        app.monitor.network_info.len(),
        app.network_history.len(),
    ))
    .style(Style::default().fg(Color::Yellow));

    frame.render_widget(footer, areas[4]);
}
