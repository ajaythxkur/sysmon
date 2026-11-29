mod app;
mod system;
mod ui;

use crossterm::event::{self, Event};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::time::{Duration, Instant};

use app::App;
use system::SystemData;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Setup
    crossterm::terminal::enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    crossterm::execute!(stdout, crossterm::terminal::EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // State
    let mut app = App::new();
    let mut data = SystemData::new();
    let tick_rate = Duration::from_millis(1000);
    let mut last_tick = Instant::now();

    // Loop
    loop {
        terminal.draw(|f| ui::draw(f, &app, &data))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::ZERO);

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                let process_count = data.sys.processes().len();
                let visible_rows = 20; // approximate, good enough for scroll bounds
                app.on_key(key.code, process_count, visible_rows);
            }
        }

        if last_tick.elapsed() >= tick_rate {
            data.refresh();
            last_tick = Instant::now();
        }

        if app.should_quit {
            break;
        }
    }

    // Teardown
    crossterm::terminal::disable_raw_mode()?;
    crossterm::execute!(
        terminal.backend_mut(),
        crossterm::terminal::LeaveAlternateScreen
    )?;
    Ok(())
}
