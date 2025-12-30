use crate::data::packages::Package;

// Simple textual representation of an intent graph for MVP
pub fn render_graph(packages: &[Package]) -> String {
    let mut lines = Vec::new();
    lines.push("Machine: local".to_string());
    lines.push("Profile: default".to_string());
    lines.push("Packages:".to_string());
    for p in packages {
        lines.push(format!("- {} (explicit: {})", p.name, p.explicit));
    }
    lines.join("\n")
}
