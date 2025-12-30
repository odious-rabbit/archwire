mod app;
mod events;
mod git;
mod ui;
mod data;
mod mvp;

use crate::app::App;
use std::env;
use std::io;
use std::error::Error;
use std::time::Duration;
use ratatui::{backend::CrosstermBackend, Terminal};
use crossterm::execute;
use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::event::{EnableMouseCapture, DisableMouseCapture};

fn main() -> Result<(), Box<dyn Error>> {
    // CLI delta dump mode
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--delta") {
        let current = crate::data::packages::load_packages();
        let previous = crate::data::delta::load_snapshot();
        let delta = crate::data::delta::compute_delta(&current, &previous);
        let summary = crate::data::delta::format_delta(&delta);
        println!("{}", summary);
        return Ok(());
    }

    // Init terminal
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    crossterm::terminal::enable_raw_mode()?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut app = App::new();

    while app.running {
        terminal.draw(|f| ui::draw(f, &app))?;

        if crossterm::event::poll(Duration::from_millis(250))? {
            let ev = crossterm::event::read()?;
            events::handle_event(&mut app, ev);
        }
    }

    crossterm::terminal::disable_raw_mode()?;
    execute!(terminal.backend_mut(), DisableMouseCapture, LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
