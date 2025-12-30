use std::path::Path;
use std::process::Command;

pub fn ensure_repo() -> Result<(), String> {
    if Path::new(".git").exists() {
        return Ok(());
    }

    let status = Command::new("git")
    .arg("init")
    .status()
    .map_err(|e| e.to_string())?;

    if !status.success() {
        return Err("failed to init git repo".into());
    }

    Ok(())
}
