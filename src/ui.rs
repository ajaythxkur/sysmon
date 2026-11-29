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

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_048_576 {
        format!("{:.1} MB/s", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1_024 {
        format!("{:.1} KB/s", bytes as f64 / 1_024.0)
    } else {
        format!("{} B/s", bytes)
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

pub fn draw(f: &mut Frame, app: &App, data: &SystemData) {
    let sys = &data.sys;

    let cpu_count = data.sys.cpus().len();
    let core_rows = ((cpu_count + 3) / 4) as u16; // 4 cores per row, rounded up

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),                 // system info
            Constraint::Length(core_rows * 3 + 1), // per-core CPU
            Constraint::Length(5),                 // global gauges
            Constraint::Length(3),                 // network I/O
            Constraint::Min(10),                   // process table
            Constraint::Length(1),                 // shortcut bar
        ])
        .split(f.area());

    let top_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[2]);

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

    // Per-core CPU bars
    let cpus: Vec<_> = data.sys.cpus().iter().collect();
    let core_area = chunks[1];

    // split core_area into rows of 4
    let num_rows = (cpus.len() + 3) / 4;
    let row_constraints: Vec<Constraint> = (0..num_rows).map(|_| Constraint::Length(3)).collect();

    let core_rows_areas = Layout::default()
        .direction(Direction::Vertical)
        .constraints(row_constraints)
        .split(core_area);

    for (row_idx, row_area) in core_rows_areas.iter().enumerate() {
        let start = row_idx * 4;
        let end = (start + 4).min(cpus.len());
        let row_cpus = &cpus[start..end];

        let col_constraints: Vec<Constraint> = row_cpus
            .iter()
            .map(|_| Constraint::Ratio(1, row_cpus.len() as u32))
            .collect();

        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(col_constraints)
            .split(*row_area);

        for (col_idx, cpu) in row_cpus.iter().enumerate() {
            let usage = cpu.cpu_usage() as f64;
            let gauge = Gauge::default()
                .block(
                    Block::default()
                        .title(format!(" {} ", cpu.name()))
                        .borders(Borders::ALL),
                )
                .gauge_style(Style::default().fg(gauge_color(usage)))
                .percent(usage as u16);
            f.render_widget(gauge, cols[col_idx]);
        }
    }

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

    let (rx, tx) = data.network_io();
    let net_text = format!(
        "  ↓ Download: {}    ↑ Upload: {}",
        format_bytes(rx),
        format_bytes(tx)
    );
    let net_panel = Paragraph::new(net_text)
        .style(Style::default().fg(Color::Cyan))
        .block(
            Block::default()
                .title(" Network I/O ")
                .borders(Borders::ALL),
        );
    f.render_widget(net_panel, chunks[3]);

    let mut processes: Vec<_> = sys.processes().values().collect();

    match &app.sort_mode {
        crate::app::SortMode::Cpu => {
            processes.sort_by(|a, b| b.cpu_usage().partial_cmp(&a.cpu_usage()).unwrap())
        }
        crate::app::SortMode::Memory => processes.sort_by(|a, b| b.memory().cmp(&a.memory())),
        crate::app::SortMode::Name => processes.sort_by(|a, b| a.name().cmp(b.name())),
    }

    let visible = chunks[4].height.saturating_sub(4) as usize;
    let start = app.scroll_offset;
    let end = (start + visible).min(processes.len());

    let header = Row::new(vec!["PID", "Process Name", "CPU %", "Memory (MB)"])
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .height(1);

    let rows: Vec<Row> = processes[start..end]
        .iter()
        .map(|p| {
            Row::new(vec![
                Cell::from(p.pid().to_string()),
                Cell::from(p.name().to_string_lossy().into_owned()),
                Cell::from(format!("{:.1}", p.cpu_usage())),
                Cell::from(format!("{:.1}", p.memory() as f64 / 1_048_576.0)),
            ])
        })
        .collect();

    let title = format!(
        " Processes — sort: {} ",
        app.sort_mode.label()
    );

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
    .block(Block::default().title(title).borders(Borders::ALL));

    f.render_widget(process_table, chunks[4]);

    let shortcuts = Paragraph::new(" q: quit   s: cycle sort   ↑↓: scroll ")
        .style(Style::default().fg(Color::DarkGray).bg(Color::Reset));
    f.render_widget(shortcuts, chunks[5]);
}
