use ratatui::{Frame, layout::Rect, widgets::{Block, Borders, Paragraph},};

pub fn render_graph(f: &mut Frame, app: &crate::app::App, area: Rect) {
    // Render the textual graph from MVP module
    let text = crate::mvp::graph::render_graph(&app.packages);
    let p = Paragraph::new(text).block(Block::default().borders(Borders::ALL).title("Intent Graph"));
    f.render_widget(p, area);
}
