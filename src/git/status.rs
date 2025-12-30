use std::process::Command;

pub fn has_changes() -> bool {
    let output = Command::new("git")
    .args(["status", "--porcelain"])
    .output();

    if let Ok(out) = output {
        !out.stdout.is_empty()
    } else {
        false
    }
}
