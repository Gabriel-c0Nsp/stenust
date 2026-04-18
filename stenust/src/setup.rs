use std::fmt::Error;
use std::io::stderr;
use crossterm::terminal::disable_raw_mode;
use ratatui::backend::CrosstermBackend;

use ratatui::Terminal;

pub fn init() -> Terminal<CrosstermBackend<std::io::Stderr>> {
    let mut terminal = Terminal::new(CrosstermBackend::new(stderr())).expect("Failed to initialize terminal");
    terminal.clear().expect("Failed to clear terminal");
    terminal.hide_cursor().expect("Failed to hide cursor");
    disable_raw_mode().expect("Failed to disable raw mode");
    terminal
}