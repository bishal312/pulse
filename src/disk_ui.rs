use ratatui::{
    Frame,
    layout::Constraint,
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
};

use crate::app::App;

/// Converts a byte count into a human-readable GI_B string.
fn format_bytes(bytes: u64) -> String {
    const GI_B: f64 = 1024.0 * 1024.0 * 1024.0;
    format!("{:.2} GI_B", bytes as f64 / GI_B)
}

/// Renders the disk monitor view: header, storage table, and status footer.
pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    // Top banner
    let header = Paragraph::new("PULSE  /  DISK MONITOR ")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL));

    // Split viewport vertically into header, main table, and footer
    let chunks = ratatui::layout::Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(2),
    ])
    .split(area);

    frame.render_widget(header, chunks[0]);

    // Build table rows from detected disk metrics
    let rows: Vec<Row> = app
        .monitor
        .disk_info
        .iter()
        .map(|disk| {
            let used = disk.used_space();
            let ratio = disk.usage_ratio();

            let removable = if disk.is_removable { "Yes" } else { "No" };
            let usage = format!("{:.1}%", ratio * 100.0);

            // Highlight usage severity: red >= 90%, yellow >= 75%, green otherwise
            let usage_color = if ratio >= 0.90 {
                Color::Red
            } else if ratio >= 0.75 {
                Color::Yellow
            } else {
                Color::Green
            };

            Row::new(vec![
                Cell::from(disk.name.clone()),
                Cell::from(disk.mount_point.clone()),
                Cell::from(disk.file_system.clone()),
                Cell::from(format_bytes(used)),
                Cell::from(format_bytes(disk.available_space)),
                Cell::from(usage).style(
                    Style::default()
                        .fg(usage_color)
                        .add_modifier(Modifier::BOLD),
                ),
                Cell::from(removable),
            ])
        })
        .collect();

    // Column headers (note: "FILESYSEM" is missing a 'T' if you want "FILESYSTEM")
    let table_header = Row::new(vec![
        "DISK",
        "MOUNT",
        "FILESYSEM",
        "USED",
        "FREE",
        "USAGE",
        "REMOVABLE",
    ])
    .style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    );

    let table = Table::new(
        rows,
        [
            Constraint::Length(12),
            Constraint::Length(14),
            Constraint::Length(12),
            Constraint::Length(13),
            Constraint::Length(13),
            Constraint::Length(9),
            Constraint::Length(11),
        ],
    )
    .header(table_header)
    .block(
        Block::default()
            .title(" STORAGE DEVICES ")
            .borders(Borders::ALL),
    )
    .column_spacing(1);

    frame.render_widget(table, chunks[1]);

    // Footer with disk count, polling interval, and keybind hints
    let footer = Paragraph::new(format!(
        "Detected disks: {} | Refresh: 10 seconds | Esc: Dashboard | q: Quit ",
        app.monitor.disk_info.len()
    ))
    .style(Style::default().fg(Color::Yellow));

    frame.render_widget(footer, chunks[2]);
}
