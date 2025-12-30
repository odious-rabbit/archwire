use std::process::Command;

#[derive(Clone)]
pub struct SnapshotTag {
    pub package: String,
    pub action: String,
    pub danger: usize,
    pub note: String,
}

pub fn create_snapshot(label: &str) -> Option<String> {
    let output = Command::new("snapper")
    .args(["create", "--description", label])
    .output()
    .ok()?;

    if output.status.success() {
        Some(label.to_string())
    } else {
        None
    }
}

pub fn snapshot_available() -> bool {
    Command::new("which")
    .arg("snapper")
    .output()
    .map(|o| o.status.success())
    .unwrap_or(false)
}
