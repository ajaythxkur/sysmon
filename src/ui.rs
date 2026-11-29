use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::Text,
    widgets::{Block, Borders, Cell, Gauge, Paragraph, Row, Table},
};

use crate::app::App;
use crate::system::SystemData;

fn gauge_color(pct: f64) -> Color {
    if pct >= 80.0 {
        Color::Red
    } else if pct >= 50.0 {
        Color::Yellow
    } else {
        Color::Green
    }
}

fn info_row(label: &str, value: &str) -> ratatui::text::Line<'static> {
    use ratatui::style::Modifier;
    use ratatui::text::Span;
    ratatui::text::Line::from(vec![
        Span::styled(
            format!("{}: ", label),
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(value.to_string(), Style::default().fg(Color::White)),
    ])
}

pub fn draw(f: &mut Frame, _app: &App, data: &SystemData) {
    let sys = &data.sys;

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8), // system info panel
            Constraint::Length(5), // cpu + memory gauges
            Constraint::Min(10),   // process table
        ])
        .split(f.area());

    let top_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[1]);

    let info_text = Text::from(vec![
        info_row("Host", &data.hostname),
        info_row("OS  ", &data.os_name),
        info_row("Kernel", &data.kernel_version),
        info_row("CPU ", &data.cpu_brand),
        info_row("RAM ", &format!("{:.1} GB", data.total_memory_gb)),
        info_row("Up  ", &SystemData::uptime_string()),
    ]);

    let info_panel = Paragraph::new(info_text).block(
        Block::default()
            .title(" System Info ")
            .borders(Borders::ALL),
    );

    f.render_widget(info_panel, chunks[0]);

    let global_cpu = sys.global_cpu_usage();
    let cpu_gauge = Gauge::default()
        .block(Block::default().title(" CPU Usage ").borders(Borders::ALL))
        .gauge_style(Style::default().fg(gauge_color(global_cpu as f64)))
        .percent(global_cpu as u16);
    f.render_widget(cpu_gauge, top_chunks[0]);

    let total_mem = sys.total_memory() as f64;
    let used_mem = sys.used_memory() as f64;
    let mem_pct = if total_mem > 0.0 {
        (used_mem / total_mem) * 100.0
    } else {
        0.0
    };
    let mem_gauge = Gauge::default()
        .block(
            Block::default()
                .title(" Memory Usage ")
                .borders(Borders::ALL),
        )
        .gauge_style(Style::default().fg(gauge_color(mem_pct)))
        .label(format!(
            "{:.1} GB / {:.1} GB ({:.1}%)",
            used_mem / 1_073_741_824.0,
            total_mem / 1_073_741_824.0,
            mem_pct
        ))
        .percent(mem_pct as u16);
    f.render_widget(mem_gauge, top_chunks[1]);

    let mut processes: Vec<_> = sys.processes().values().collect();
    processes.sort_by(|a, b| b.cpu_usage().partial_cmp(&a.cpu_usage()).unwrap());

    let header = Row::new(vec!["PID", "Process Name", "CPU %", "Memory (MB)"])
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .height(1);

    let rows: Vec<Row> = processes
        .iter()
        .take(chunks[2].height.saturating_sub(4) as usize)
        .map(|p| {
            Row::new(vec![
                Cell::from(p.pid().to_string()),
                Cell::from(p.name().to_string_lossy().into_owned()),
                Cell::from(format!("{:.1}", p.cpu_usage())),
                Cell::from(format!("{:.1}", p.memory() as f64 / 1_048_576.0)),
            ])
        })
        .collect();

    let process_table = Table::new(
        rows,
        &[
            Constraint::Length(8),
            Constraint::Length(20),
            Constraint::Length(10),
            Constraint::Length(15),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .title(" Active System Processes (Press 'q' to Quit) ")
            .borders(Borders::ALL),
    );

    f.render_widget(process_table, chunks[2]);
}
