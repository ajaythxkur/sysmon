use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Gauge, Row, Table},
};
use sysinfo::System;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Terminal setup
    crossterm::terminal::enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    crossterm::execute!(stdout, crossterm::terminal::EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Initialize system tracker
    let mut sys = System::new_all();
    sys.refresh_all();

    // Application loop
    let tick_rate = Duration::from_millis(1000);
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| ui(f, &sys))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::from_secs(0));

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if let KeyCode::Char('q') = key.code {
                    break;
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            sys.refresh_all();
            last_tick = Instant::now();
        }
    }

    // Restore terminal
    crossterm::terminal::disable_raw_mode()?;
    crossterm::execute!(
        terminal.backend_mut(),
        crossterm::terminal::LeaveAlternateScreen
    )?;
    Ok(())
}

fn ui(f: &mut ratatui::Frame<'_>, sys: &System) {
    // Vertical layout splitting Telemetry and Process Grid
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(7), Constraint::Min(10)].as_ref())
        .split(f.area());

    // Top section split: CPU meter left, RAM meter right
    let top_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)].as_ref())
        .split(chunks[0]);

    // 1. Calculate CPU percentage
    let global_cpu = sys.global_cpu_usage();
    let cpu_usage = Gauge::default()
        .block(Block::default().title(" CPU Usage ").borders(Borders::ALL))
        .gauge_style(Style::default().fg(Color::Cyan))
        .percent(global_cpu as u16);

    f.render_widget(cpu_usage, top_chunks[0]);

    // 2. Calculate Memory Percentage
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
        .gauge_style(Style::default().fg(Color::Magenta))
        .label(format!(
            "{:.1} GB / {:.1} GB ({:.1}%)",
            used_mem / 1_073_741_824.0,
            total_mem / 1_073_741_824.0,
            mem_pct
        ))
        .percent(mem_pct as u16);

    f.render_widget(mem_gauge, top_chunks[1]);

    // 3. Processes Information Gathering & Sorting
    let mut processes: Vec<_> = sys.processes().values().collect();
    // Sort processes in descending order based on CPU consumption
    processes.sort_by(|a, b| b.cpu_usage().partial_cmp(&a.cpu_usage()).unwrap());
    let header_cells = vec!["PID", "Process Name", "CPU %", "Memory (MB)"];
    let header = Row::new(header_cells)
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .height(1);

    // Dynamic text truncating if window layout size changes
    let rows: Vec<Row> = processes
        .iter()
        .take(chunks[1].height.saturating_sub(4) as usize)
        .map(|p| {
            let pid = p.pid().to_string();
            let name = p.name().to_string_lossy();
            let cpu = format!("{:.1}", p.cpu_usage());
            let mem = format!("{:.1}", (p.memory() as f64) / 1_048_576.0);
            Row::new(vec![
                Cell::from(pid),
                Cell::from(name),
                Cell::from(cpu),
                Cell::from(mem),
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

    f.render_widget(process_table, chunks[1]);
}
