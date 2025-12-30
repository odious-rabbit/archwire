use std::process::Command;

use super::{repo, status};

pub fn commit(message: &str) -> Result<(), String> {
    repo::ensure_repo()?;

    if !status::has_changes() {
        return Ok(());
    }

    let add = Command::new("git")
    .args(["add", "-A"])
    .status()
    .map_err(|e| e.to_string())?;

    if !add.success() {
        return Err("git add failed".into());
    }

    let commit = Command::new("git")
    .args(["commit", "-m", message])
    .status()
    .map_err(|e| e.to_string())?;

    if !commit.success() {
        return Err("git commit failed".into());
    }

    Ok(())
}
