use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::data::packages::Package;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChangeType {
    Added,
    Removed,
    Updated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaItem {
    pub name: String,
    pub change: ChangeType,
    pub prev_version: Option<String>,
    pub curr_version: Option<String>,
    pub explicit: Option<bool>,
    pub reason: Option<DeltaReason>,
}
pub enum DeltaReason {
    ExplicitInstall,
    DependencyInstall {
        parents: Vec<String>,
    },
    DependencyUpdate {
        parents: Vec<String>,
    },
}

// Compute a simple delta between current and previous package lists by name and version
pub fn compute_delta(current: &[Package], previous: &[Package]) -> Vec<DeltaItem> {
    // Build name -> version maps
    let mut prev_map: HashMap<String, String> = HashMap::new();
    for p in previous {
        prev_map.insert(p.name.clone(), p.version.clone());
    }
    let mut curr_map: HashMap<String, String> = HashMap::new();
    for p in current {
        curr_map.insert(p.name.clone(), p.version.clone());
    }

    let mut delta: Vec<DeltaItem> = Vec::new();

    // Added
    for (name, ver) in curr_map.iter() {
        if !prev_map.contains_key(name) {
            delta.push(DeltaItem {
                name: name.clone(),
                change: ChangeType::Added,
                prev_version: None,
                curr_version: Some(ver.clone()),
            });
        }
    }
    // Removed
    for (name, prev_ver) in prev_map.iter() {
        if !curr_map.contains_key(name) {
            delta.push(DeltaItem {
                name: name.clone(),
                change: ChangeType::Removed,
                prev_version: Some(prev_ver.clone()),
                curr_version: None,
            });
        }
    }
    // Updated
    for (name, curr_ver) in curr_map.iter() {
        if let Some(prev_ver) = prev_map.get(name) {
            if curr_ver != prev_ver {
                delta.push(DeltaItem {
                    name: name.clone(),
                    change: ChangeType::Updated,
                    prev_version: Some(prev_ver.clone()),
                    curr_version: Some(curr_ver.clone()),
                });
            }
        }
    }

    delta
}

// Snapshot path derived from ARCHWIRE_SNAPSHOT or HOME as fallback
pub fn snapshot_path() -> PathBuf {
    if let Ok(p) = std::env::var("ARCHWIRE_SNAPSHOT") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    Path::new(&home).join(".cache").join("archwire").join("state.json")
}

pub fn load_snapshot() -> Vec<Package> {
    let path = snapshot_path();
    if path.exists() {
        if let Ok(data) = fs::read_to_string(&path) {
            if let Ok(list) = serde_json::from_str::<Vec<Package>>(&data) {
                return list;
            }
        }
    }
    Vec::new()
}

pub fn save_snapshot(current: &[Package]) -> std::io::Result<()> {
    let path = snapshot_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let s = serde_json::to_string_pretty(current).unwrap();
    std::fs::write(path, s)
}

// Convenience: render a compact summary string for UI
pub fn format_delta(delta: &[DeltaItem]) -> String {
    let mut added = 0;
    let mut removed = 0;
    let mut updated = 0;
    for d in delta {
        match d.change {
            ChangeType::Added => added += 1,
            ChangeType::Removed => removed += 1,
            ChangeType::Updated => updated += 1,
        }
    }
    let mut s = format!("Changes: +{} / -{} / ~{}", added, removed, updated);
    // show up to 5 example entries for quick sanity
    if !delta.is_empty() {
        s.push_str(" [");
        for (i, d) in delta.iter().take(5).enumerate() {
            if i > 0 { s.push_str(", "); }
            s.push_str(&format!("{}: {}", d.name, format_change_short(d.change)));
        }
        s.push(']');
    }
    s
}

fn format_change_short(c: ChangeType) -> &'static str {
    match c {
        ChangeType::Added => "+",
        ChangeType::Removed => "-",
        ChangeType::Updated => "~",
    }
}

// Convenience: render delta lines for UI
pub fn render_delta_lines(delta: &[DeltaItem]) -> Vec<String> {
    delta.iter().map(|d| {
        let sign = match d.change { ChangeType::Added => "+", ChangeType::Removed => "-", ChangeType::Updated => "~" };
        let mut s = format!("{} {}", sign, d.name);
        if let (Some(p), Some(c)) = (&d.prev_version, &d.curr_version) {
            s.push_str(&format!(" {}->{}", p, c));
        } else if let Some(cv) = &d.curr_version {
            s.push_str(&format!(" {}", cv));
        } else if let Some(pv) = &d.prev_version {
            s.push_str(&format!(" {}", pv));
        }
        s
    }).collect()
}

// Convenience: visible delta lines for UI, supports expansion
pub fn visible_delta_lines(delta: &[DeltaItem], expanded: bool) -> Vec<String> {
    let mut lines = render_delta_lines(delta);
    if !expanded && lines.len() > 5 {
        lines.truncate(5);
    }
    lines
}

// Delta panel text helper for UI end-to-end testing
pub fn delta_panel_text(app: &crate::app::App) -> String {
    // Package delta header
    let mut content = format_delta(&app.delta_items);
    // Package delta lines (limited by expansion)
    let pkg_lines = visible_delta_lines(&app.delta_items, app.delta_expand);
    if !pkg_lines.is_empty() {
        content.push('\n');
        content.push_str(&pkg_lines.join("\n"));
    }
    // Note: Script delta panel removed in this patch; keep surface stable
    if let Some(ref pv) = app.delta_preview {
        if !pv.is_empty() {
            content.push_str("\n");
            content.push_str(pv);
        }
    }
    content
}

// Re-export serde derive in this module to avoid warnings in downstream crates
#[allow(unused_imports)]
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::packages::Package;
    use crate::app::App;

    fn pkg(name: &str, ver: &str) -> Package {
        Package {
            name: name.to_string(),
            version: ver.to_string(),
            size: String::new(),
            explicit: true,
            profile: "default".to_string(),
            machine: "local".to_string(),
            depends_on: vec![],
            reverse_deps: vec![],
        }
    }

    #[test]
    fn delta_panel_text_includes_header_and_lines() {
        let mut app = App::new();
        app.delta_items = vec![DeltaItem{ name: "alpha".to_string(), change: ChangeType::Added, prev_version: None, curr_version: Some("1".to_string()) }];
        app.delta_expand = false;
        let s = delta_panel_text(&app);
        assert!(s.contains("alpha"));
        assert!(s.starts_with("Changes:"));
    }

    #[test]
    fn packages_have_dependencies_loaded() {
        let packages = crate::data::packages::load_packages();
        // Find a package that should have dependencies (glibc is a good candidate)
        let glibc = packages.iter().find(|p| p.name == "glibc");
        if let Some(glibc_pkg) = glibc {
            // glibc should have some dependencies
            assert!(!glibc_pkg.depends_on.is_empty(), "glibc should have dependencies loaded");
        } else {
            // If glibc isn't found, just check that we have packages loaded
            assert!(!packages.is_empty(), "packages should be loaded");
        }
    }
}
