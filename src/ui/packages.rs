use ratatui::{layout::Rect, widgets::{Block, Borders, List, ListItem}, Frame};
use crate::app::App;

pub fn render_packages(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .packages
        .iter()
        .enumerate()
        .map(|(i, pkg)| {
            let selected = if i == app.selected { "> " } else { "  " };
            ListItem::new(format!("{}{} ({})", selected, pkg.name, pkg.version))
        })
        .collect();

    let packages_list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Packages"))
        .style(ratatui::style::Style::default());
    f.render_widget(packages_list, area);
}
