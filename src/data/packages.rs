/* Archwire: MVP package representation and ingestion */
use std::collections::HashSet;
use std::process::Command;
use serde::{Serialize, Deserialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub size: String,
    pub explicit: bool,
    pub profile: String,
    pub machine: String,
    pub depends_on: Vec<String>,
    pub reverse_deps: Vec<String>,
}

pub fn load_packages() -> Vec<Package> {
    // Determine explicitly installed packages via pacman -Qe
    let explicit_output = Command::new("pacman")
        .args(["-Qe"])
        .output();

    let explicit_set: HashSet<String> = match explicit_output {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            stdout
                .lines()
                .map(|l| l.trim().split_whitespace().next().unwrap_or("").to_string())
                .filter(|s| !s.is_empty())
                .collect()
        }
        _ => HashSet::new(),
    };

    // Get all installed packages with version info
    let output = Command::new("pacman")
        .args(["-Q"])
        .output();

    let mut packages = match output {
        Ok(output) => {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                stdout
                    .lines()
                    .filter_map(|line| {
                        let parts: Vec<&str> = line.split_whitespace().collect();
                        if parts.len() >= 2 {
                            let name = parts[0].to_string();
                            let version = parts[1].to_string();
                            Some(Package {
                                name: name.clone(),
                                version,
                                size: String::new(),
                                explicit: explicit_set.contains(&name),
                                profile: "default".to_string(),
                                machine: "local".to_string(),
                                depends_on: Vec::new(),
                                reverse_deps: Vec::new(),
                            })
                        } else {
                            None
                        }
                    })
                    .collect()
            } else {
                vec![]
            }
        }
        Err(_) => vec![],
    };

    // Load dependency information for each package
    load_dependencies(&mut packages);

    packages
}

/// Load dependency information for all packages
fn load_dependencies(packages: &mut Vec<Package>) {
    // Create a name -> package index for fast lookup
    let mut package_index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (i, pkg) in packages.iter().enumerate() {
        package_index.insert(pkg.name.clone(), i);
    }

    // Load dependencies for each package
    for pkg in packages.iter_mut() {
        if let Some(deps) = get_package_dependencies(&pkg.name) {
            pkg.depends_on = deps;
        }
    }

    // Calculate reverse dependencies
    for i in 0..packages.len() {
        let package_name = packages[i].name.clone();
        let depends_on = packages[i].depends_on.clone();

        for dep_name in depends_on {
            if let Some(&dep_idx) = package_index.get(&dep_name) {
                packages[dep_idx].reverse_deps.push(package_name.clone());
            }
        }
    }
}

/// Get dependencies for a specific package using pacman -Qi
fn get_package_dependencies(package_name: &str) -> Option<Vec<String>> {
    let output = Command::new("pacman")
        .args(["-Qi", package_name])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            parse_dependencies_from_info(&stdout)
        }
        _ => None,
    }
}

/// Parse dependency information from pacman -Qi output
fn parse_dependencies_from_info(info_output: &str) -> Option<Vec<String>> {
    let mut dependencies = Vec::new();
    let mut in_depends_section = false;

    for line in info_output.lines() {
        let line = line.trim();

        if line.starts_with("Depends On") {
            in_depends_section = true;
            // Parse the first line after "Depends On :"
            if let Some(colon_pos) = line.find(':') {
                let deps_str = &line[colon_pos + 1..].trim();
                if !deps_str.is_empty() && *deps_str != "None" {
                    parse_dependency_line(deps_str, &mut dependencies);
                }
            }
            continue;
        }

        if in_depends_section && line.starts_with("Required By") {
            // We've reached the next section
            break;
        }

        if in_depends_section && !line.is_empty() && !line.starts_with("Depends On") {
            // Continuation lines
            parse_dependency_line(line, &mut dependencies);
        }
    }

    Some(dependencies)
}

/// Parse a line of dependency information
fn parse_dependency_line(line: &str, dependencies: &mut Vec<String>) {
    // Dependencies are separated by spaces, and may include version constraints
    // We only care about the package name, not version constraints
    for dep in line.split_whitespace() {
        // Remove version constraints (anything after <>=)
        let dep_name = dep.split(['<', '>', '='].as_ref()).next().unwrap_or(dep);
        let dep_name = dep_name.trim();

        if !dep_name.is_empty() && dep_name != "None" {
            dependencies.push(dep_name.to_string());
        }
    }
}
