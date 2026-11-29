use crossterm::event::KeyCode;

#[derive(Clone, PartialEq)]
pub enum SortMode {
    Cpu,
    Memory,
    Name,
}

impl SortMode {
    pub fn next(&self) -> SortMode {
        match self {
            SortMode::Cpu => SortMode::Memory,
            SortMode::Memory => SortMode::Name,
            SortMode::Name => SortMode::Cpu,
        }
    }

    pub fn label(&self) -> &str {
        match self {
            SortMode::Cpu => "CPU%",
            SortMode::Memory => "Memory",
            SortMode::Name => "Name",
        }
    }
}

pub struct App {
    pub should_quit: bool,
    pub scroll_offset: usize,
    pub sort_mode: SortMode,
}

impl App {
    pub fn new() -> Self {
        Self {
            should_quit: false,
            scroll_offset: 0,
            sort_mode: SortMode::Cpu,
        }
    }

    pub fn on_key(&mut self, key: KeyCode, process_count: usize, visible_rows: usize) {
        match key {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('s') => {
                self.sort_mode = self.sort_mode.next();
                self.scroll_offset = 0;
            }
            KeyCode::Down => {
                if self.scroll_offset + visible_rows < process_count {
                    self.scroll_offset += 1;
                }
            }
            KeyCode::Up => {
                if self.scroll_offset > 0 {
                    self.scroll_offset -= 1;
                }
            }
            _ => {}
        }
    }
}
