use crate::data::packages::Package;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Dashboard,
    Packages,
    Graph,
    Scripts,
    Help,
}

pub struct App {
    pub running: bool,
    pub screen: Screen,
    pub packages: Vec<Package>,
    pub selected: usize,
    pub message: Option<String>,
    pub delta_preview: Option<String>,
    pub delta_items: Vec<crate::data::delta::DeltaItem>,
    pub delta_expand: bool,
}

impl App {
    pub fn new() -> Self {
        // Load packages first to construct delta; delta will be computed against prior snapshot
        let pkgs = crate::data::packages::load_packages();
        // Compute delta against last snapshot if available
        let previous = crate::data::delta::load_snapshot();
        let delta_items = crate::data::delta::compute_delta(&pkgs, &previous);
        let delta_preview = crate::data::delta::format_delta(&delta_items);
        // Persist the current state for future deltas
        let _ = crate::data::delta::save_snapshot(&pkgs);

        Self {
            running: true,
            screen: Screen::Dashboard,
            packages: pkgs,
            selected: 0,
            message: None,
            delta_preview: Some(delta_preview),
            delta_items,
            delta_expand: false,
        }
    }
}
