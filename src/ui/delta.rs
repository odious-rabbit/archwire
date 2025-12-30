use ratatui::{Frame, layout::Rect, widgets::{Block, Borders, Paragraph},};

pub fn render_delta_panel(f: &mut Frame, app: &crate::app::App, area: Rect) {
    // Packages delta only (Script panel removed)
    let content = crate::data::delta::delta_panel_text(app);
    let p = Paragraph::new(content).block(Block::default().borders(Borders::ALL).title("Changes"));
    f.render_widget(p, area);
}
