use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Gauge, Paragraph},
};

use crate::app::App;

fn format_bytes(bytes: u64) -> String {
    let gib = bytes as f64 / 1024.0_f64.powi(3);
    format!("{gib:.2} GiB")
}

fn format_uptime(second: u64) -> String {
    let days = second / 86_400;
    let hours = (second % 86_400) / 3_600;
    let minutes = second % 3_600;

    format!("{days}d {hours}h {minutes}m {second}s ")
}

pub fn render(frame: &mut Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(6),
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

    // cpu panel
    let cpu_area = Layout::vertical([Constraint::Length(4), Constraint::Min(3)])
        .margin(1)
        .split(columns[0]);

    let cpu_usage = app.monitor.cpu_usage().clamp(0.0, 100.0);

    let cpu_gauge = Gauge::default()
        .block(Block::default().title(" CPU USAGE ").borders(Borders::ALL))
        .gauge_style(Style::default().fg(Color::Cyan).bg(Color::DarkGray))
        .ratio((cpu_usage / 100.0) as f64)
        .label(format!("{cpu_usage:.1}%"));

    frame.render_widget(cpu_gauge, cpu_area[0]);

    // Individual CPU cores
    let mut core_text = format!(
        "{}\nFrequency: {} MHz\n\n",
        app.monitor.cpu_brand,
        app.monitor.cpu_frequency(),
    );

    for (index, cpu) in app.monitor.cpus().iter().enumerate() {
        core_text.push_str(&format!("core {:02}: {:>5.1}%\n", index + 1, cpu.usage()));
    }

    let cpu_details = Paragraph::new(core_text).block(
        Block::default()
            .title(" CPU DETAILS ")
            .borders(Borders::ALL),
    );

    frame.render_widget(cpu_details, cpu_area[1]);

    // Memory panel
    let memory_area = Layout::vertical([Constraint::Length(4), Constraint::Min(3)])
        .margin(1)
        .split(columns[1]);

    let memory_usages = app.monitor.memory_usage();

    let memory_gauge = Gauge::default()
        .block(
            Block::default()
                .title(" MEMORY USAGE ")
                .borders(Borders::ALL),
        )
        .gauge_style(Style::default().fg(Color::Green).bg(Color::DarkGray))
        .ratio(memory_usages.clamp(0.0, 1.0))
        .label(format!("{:.1}%", memory_usages * 100.0));

    frame.render_widget(memory_gauge, memory_area[0]);

    let memory_details = Paragraph::new(format!(
        "Used:      {}\nTotal:      {}\nAvailable: {}",
        format_bytes(app.monitor.used_memory()),
        format_bytes(app.monitor.total_memory()),
        format_bytes(app.monitor.available_memory()),
    ))
    .block(
        Block::default()
            .title(" MEMORY DETAILS ")
            .borders(Borders::ALL),
    );

    frame.render_widget(memory_details, memory_area[1]);

    // System Information
    let system_info = Paragraph::new(format!(
        "Host: {} | OS: {} | Kernel: {} | Uptime: {}",
        app.monitor.hostname,
        app.monitor.os_name,
        app.monitor.kernel_version,
        format_uptime(app.monitor.uptime_seconds)
    ));

    frame.render_widget(system_info, areas[2]);

    // Footer
    let footer = Paragraph::new(format!(" q: quite | Refresh ticks: {}", app.tick_count))
        .style(Style::default().fg(Color::Yellow));

    frame.render_widget(footer, areas[3]);
}
