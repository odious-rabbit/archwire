use crossterm::event::{Event, KeyCode};
use crate::app::{App, Screen};

pub fn handle_event(app: &mut App, event: Event) {
    if let Event::Key(key) = event {
        match key.code {
            KeyCode::Char('q') => app.running = false,

            KeyCode::Char('1') => app.screen = Screen::Dashboard,
            KeyCode::Char('2') => app.screen = Screen::Packages,
            KeyCode::Char('3') => app.screen = Screen::Scripts,
            KeyCode::Char('4') => app.screen = Screen::Graph,
            KeyCode::Char('?') => app.screen = Screen::Help,

            KeyCode::Up => if app.selected > 0 { app.selected -= 1 },
            KeyCode::Down => if app.selected + 1 < app.packages.len() { app.selected += 1 },

            _ => {}
        }
    }
}
