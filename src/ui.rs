use color_eyre::owo_colors::style;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin},
    style::{Color, Modifier, Style},
    symbols::Marker,
    widgets::{Axis, Block, Borders, Chart, Dataset, Gauge, GraphType, Paragraph, Wrap},
};

use crate::app::App;

fn panel<'a>(title: &'a str) -> Block<'a> {
    Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
}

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
        Constraint::Length(5),
        Constraint::Min(10),
        Constraint::Length(4),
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
        .block(panel(""));

    frame.render_widget(header, areas[0]);

    // Summary Cards
    let summary = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
        .horizontal_margin(1)
        .split(areas[1]);

    let cpu_usage = app.monitor.cpu_usage().clamp(0.0, 100.0);

    let cpu_gauge = Gauge::default()
        .block(Block::default().title(" CPU USAGE ").borders(Borders::ALL))
        .gauge_style(Style::default().fg(Color::Cyan).bg(Color::DarkGray))
        .ratio((cpu_usage / 100.0) as f64)
        .label(format!("{cpu_usage:.1}%"));

    frame.render_widget(cpu_gauge, summary[0]);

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

    frame.render_widget(memory_gauge, summary[1]);

    //Main Content

    let main = Layout::horizontal([Constraint::Percentage(65), Constraint::Percentage(35)])
        .split(areas[2]);

    // CPU History Chart
    let cpu_points: Vec<(f64, f64)> = app
        .cpu_history
        .iter()
        .enumerate()
        .map(|(index, usage)| (index as f64, *usage))
        .collect();

    let cpu_detaset = Dataset::default()
        .name("CPU")
        .marker(Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(Color::Cyan))
        .data(&cpu_points);

    let cpu_chart = Chart::new(vec![cpu_detaset])
        .block(panel(" CPU HISTORY | LAST 60 SECONDS "))
        .x_axis(
            Axis::default()
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, 59.0])
                .labels(["0s", "30s", "60s"]),
        )
        .y_axis(
            Axis::default()
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, 100.0])
                .labels(["0%", "50%", "100%"]),
        );

    frame.render_widget(cpu_chart, main[0]);

    // Right Side Panels
    let right =
        Layout::vertical([Constraint::Percentage(55), Constraint::Percentage(45)]).split(main[1]);

    // CPU Cors

    let mut core_text = String::new();

    for (index, cpu) in app.monitor.cpus().iter().enumerate() {
        core_text.push_str(&format!("Core {:02} {:5.1}%\n", index + 1, cpu.usage()));
    }

    if core_text.is_empty() {
        core_text.push_str("CPU information unavailable");
    }

    let cores = Paragraph::new(core_text)
        .block(panel(" CPU CORES "))
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: true });

    frame.render_widget(cores, right[0]);

    // Memory Details
    let memory_text = format!(
        "Used:  {}\nTotal: {}",
        format_bytes(app.monitor.used_memory()),
        format_bytes(app.monitor.total_memory()),
    );

    let memory_details = Paragraph::new(memory_text)
        .block(panel(" MEMORY DETAILS "))
        .style(Style::default().fg(Color::White));

    frame.render_widget(memory_details, right[1]);

    // System Information
    let system_text = format!(
        "Host: {} | OS: {} | Kernel: {} | Uptime: {}",
        app.monitor.hostname,
        app.monitor.os_name,
        app.monitor.kernel_version,
        format_uptime(app.monitor.uptime_seconds)
    );

    let system_info = Paragraph::new(system_text)
        .block(panel(" SYSTEM INFORMATION "))
        .style(Style::default().fg(Color::Gray))
        .wrap(Wrap { trim: true });

    frame.render_widget(system_info, areas[3]);

    // Footer
    let footer = Paragraph::new(format!(" q: quite | Refresh ticks: {}", app.tick_count))
        .style(Style::default().fg(Color::Yellow));

    frame.render_widget(footer, areas[4]);
}
