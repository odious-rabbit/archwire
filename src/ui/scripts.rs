use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::app::App;

pub fn render_scripts(f: &mut Frame, _app: &App, area: Rect) {
    let scripts = Paragraph::new("Scripts section")
        .block(Block::default().borders(Borders::ALL).title("Scripts"));
    f.render_widget(scripts, area);
}
