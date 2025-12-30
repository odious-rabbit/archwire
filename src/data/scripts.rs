use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Script {
    pub name: String,
    pub path: String,
    pub enabled: bool,
    pub last_run: Option<String>,
    pub last_status: Option<String>,
}

fn scripts_dir() -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".config/archwire/scripts.d")
    } else {
        PathBuf::from("/dev/null")
    }
}

pub fn load_scripts() -> Vec<Script> {
    let mut scripts = Vec::new();
    let dir = scripts_dir();
    if dir.exists() {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                        let name = stem.to_string();
                        let path = p.to_string_lossy().to_string();
                        // crude executable check on Unix; otherwise assume executable
                        let mut enabled = true;
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::PermissionsExt;
                            if let Ok(meta) = std::fs::metadata(&p) {
                                let mode = meta.permissions().mode();
                                enabled = (mode & 0o111) != 0;
                            }
                        }
                        scripts.push(Script { name, path, enabled, last_run: None, last_status: None });
                    }
                }
            }
        }
    }
    scripts
}

pub fn scripts_snapshot_path() -> PathBuf {
    if let Ok(p) = std::env::var("ARCHWIRE_SCRIPTS_SNAPSHOT") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".cache").join("archwire").join("state_scripts.json")
}

pub fn load_scripts_snapshot() -> Vec<Script> {
    let path = scripts_snapshot_path();
    if path.exists() {
        if let Ok(s) = std::fs::read_to_string(&path) {
            if let Ok(list) = serde_json::from_str::<Vec<Script>>(&s) {
                return list;
            }
        }
    }
    Vec::new()
}

pub fn save_scripts_snapshot(current: &[Script]) -> std::io::Result<()> {
    let path = scripts_snapshot_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let s = serde_json::to_string_pretty(current).unwrap();
    std::fs::write(path, s)
}

use crate::data::delta::{DeltaItem, ChangeType};

pub fn compute_script_delta(current: &[Script], previous: &[Script]) -> Vec<DeltaItem> {
    use std::collections::HashMap;
    let mut prev: HashMap<String, &Script> = HashMap::new();
    for s in previous { prev.insert(s.name.clone(), s); }
    let mut curr: HashMap<String, &Script> = HashMap::new();
    for s in current { curr.insert(s.name.clone(), s); }

    let mut delta: Vec<DeltaItem> = Vec::new();

    for (name, _) in curr.iter() {
        if !prev.contains_key(name) {
            delta.push(DeltaItem { name: name.clone(), change: ChangeType::Added, prev_version: None, curr_version: None });
        }
    }
    for (name, _) in prev.iter() {
        if !curr.contains_key(name) {
            delta.push(DeltaItem { name: name.clone(), change: ChangeType::Removed, prev_version: None, curr_version: None });
        }
    }
    for (name, cur) in curr.iter() {
        if let Some(prev_s) = prev.get(name) {
            // compare by last_run/status if available (path not tracked here)
            let mut updated = false;
            if cur.last_run != prev_s.last_run { updated = true; }
            if cur.last_status != prev_s.last_status { updated = true; }
            if updated {
                delta.push(DeltaItem { name: name.clone(), change: ChangeType::Updated, prev_version: prev_s.last_run.clone(), curr_version: cur.last_run.clone() });
            }
        }
    }
    delta
}

pub fn render_script_delta_lines(delta: &[DeltaItem]) -> Vec<String> {
    crate::data::delta::render_delta_lines(delta)
}

pub fn format_script_delta(delta: &[DeltaItem]) -> String {
    crate::data::delta::format_delta(delta)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basic_load() {
        let _ = load_scripts();
    }
}
