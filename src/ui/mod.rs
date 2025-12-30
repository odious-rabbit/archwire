pub mod packages;
pub mod scripts;
pub mod graph;
pub mod delta;

use ratatui::{layout::{Constraint, Direction, Layout}, widgets::{Block, Borders, Paragraph}, Frame};
use crate::app::{App, Screen};

pub fn draw(f: &mut Frame, app: &App) {
    // Baseline MVP: only packages delta surface
    let delta_present = !app.delta_items.is_empty();
    let delta_height = if delta_present { 6 } else { 0 };
    let mut constraints = vec![Constraint::Length(3), Constraint::Min(5)];
    if delta_present { constraints.push(Constraint::Length(delta_height)); }
    constraints.push(Constraint::Length(3));
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(&constraints)
        .split(f.size());

    // Header
    let header = Paragraph::new(format!("Archwire - {:?}", app.screen))
        .block(Block::default().borders(Borders::ALL).title("Status"));
    f.render_widget(header, chunks[0]);

    // Main content
    match app.screen {
        Screen::Dashboard => render_dashboard(f, app, chunks[1]),
        Screen::Packages => packages::render_packages(f, app, chunks[1]),
        Screen::Graph => graph::render_graph(f, app, chunks[1]),
        Screen::Scripts => scripts::render_scripts(f, app, chunks[1]),
        Screen::Help => render_help(f, chunks[1]),
    }

    // Delta panel (packages only)
    if delta_present {
        delta::render_delta_panel(f, app, chunks[2]);
        // Footer
        let footer = if let Some(msg) = &app.message {
            Paragraph::new(msg.as_str())
            .block(Block::default().borders(Borders::ALL).title("Output"))
        } else {
            Paragraph::new("1=Dashboard  2=Packages  3=Scripts  4=Graph  ?=Help  q=Quit")
                .block(Block::default().borders(Borders::ALL).title("Help"))
        };
        f.render_widget(footer, chunks[3]);
    } else {
        let footer = if let Some(msg) = &app.message {
            Paragraph::new(msg.as_str())
            .block(Block::default().borders(Borders::ALL).title("Output"))
        } else {
            Paragraph::new("1=Dashboard  2=Packages  3=Scripts  4=Graph  ?=Help  q=Quit")
                .block(Block::default().borders(Borders::ALL).title("Help"))
        };
        f.render_widget(footer, chunks[2]);
    }
}

pub fn render_dashboard(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let dashboard = Paragraph::new(format!(
        "System Dashboard\n\nLoaded {} packages",
        app.packages.len()
    ))
    .block(Block::default().borders(Borders::ALL).title("Dashboard"));
    f.render_widget(dashboard, area);
}

fn render_help(f: &mut Frame, area: ratatui::layout::Rect) {
    let help_text = r#"Archwire Controls:

  1       Switch to Dashboard
  2       Switch to Packages
  3       Switch to Scripts
  4       Show Intent Graph
  ?       Show this help
  ↑ ↓     Navigate list
  x       Print remove command
  i       Print reinstall command
  q       Quit

  Archwire is a safety-first TUI for Arch systems.
  It shows what would happen without running commands."#;

    let help = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL).title("Help"));
    f.render_widget(help, area);
}
