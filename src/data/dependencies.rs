use std::collections::{HashMap, HashSet, VecDeque};
use crate::data::packages::Package;

/// A node in the dependency tree
#[derive(Debug, Clone)]
pub struct DependencyNode {
    pub package_name: String,
    pub depth: usize,
    pub children: Vec<DependencyNode>,
}

/// Build a forward dependency tree for a package (what it depends on)
pub fn build_forward_dependency_tree(packages: &[Package], root_package: &str, max_depth: usize) -> Option<DependencyNode> {
    let package_map: HashMap<String, &Package> = packages.iter()
        .map(|p| (p.name.clone(), p))
        .collect();

    build_tree_recursive(&package_map, root_package, 0, max_depth, &mut HashSet::new())
}

/// Build a reverse dependency tree for a package (what depends on it)
pub fn build_reverse_dependency_tree(packages: &[Package], root_package: &str, max_depth: usize) -> Option<DependencyNode> {
    let package_map: HashMap<String, &Package> = packages.iter()
        .map(|p| (p.name.clone(), p))
        .collect();

    build_reverse_tree_recursive(&package_map, root_package, 0, max_depth, &mut HashSet::new())
}

/// Recursively build forward dependency tree
fn build_tree_recursive(
    package_map: &HashMap<String, &Package>,
    package_name: &str,
    current_depth: usize,
    max_depth: usize,
    visited: &mut HashSet<String>
) -> Option<DependencyNode> {
    if current_depth >= max_depth || visited.contains(package_name) {
        return None;
    }

    visited.insert(package_name.to_string());

    let package = package_map.get(package_name)?;
    let mut children = Vec::new();

    for dep_name in &package.depends_on {
        if let Some(child) = build_tree_recursive(package_map, dep_name.as_str(), current_depth + 1, max_depth, visited) {
            children.push(child);
        }
    }

    visited.remove(package_name);

    Some(DependencyNode {
        package_name: package_name.to_string(),
        depth: current_depth,
        children,
    })
}

/// Recursively build reverse dependency tree
fn build_reverse_tree_recursive(
    package_map: &HashMap<String, &Package>,
    package_name: &str,
    current_depth: usize,
    max_depth: usize,
    visited: &mut HashSet<String>
) -> Option<DependencyNode> {
    if current_depth >= max_depth || visited.contains(package_name) {
        return None;
    }

    visited.insert(package_name.to_string());

    let package = package_map.get(package_name)?;
    let mut children = Vec::new();

    for rev_dep_name in &package.reverse_deps {
        if let Some(child) = build_reverse_tree_recursive(package_map, rev_dep_name.as_str(), current_depth + 1, max_depth, visited) {
            children.push(child);
        }
    }

    visited.remove(package_name);

    Some(DependencyNode {
        package_name: package_name.to_string(),
        depth: current_depth,
        children,
    })
}

/// Flatten a dependency tree into a list of lines for display
pub fn flatten_tree(node: &DependencyNode, prefix: String, is_last: bool) -> Vec<String> {
    let mut lines = Vec::new();

    // Add current node
    let connector = if node.depth == 0 {
        ""
    } else if is_last {
        "└── "
    } else {
        "├── "
    };

    lines.push(format!("{}{}{}", prefix, connector, node.package_name));

    // Add children
    let child_prefix = if node.depth == 0 {
        String::new()
    } else if is_last {
        format!("{}    ", prefix)
    } else {
        format!("{}│   ", prefix)
    };

    for (i, child) in node.children.iter().enumerate() {
        let is_last_child = i == node.children.len() - 1;
        lines.extend(flatten_tree(child, child_prefix.clone(), is_last_child));
    }

    lines
}

/// Get dependency statistics for a package
pub fn get_dependency_stats(packages: &[Package], package_name: &str) -> Option<DependencyStats> {
    let package = packages.iter().find(|p| p.name == package_name)?;

    Some(DependencyStats {
        direct_dependencies: package.depends_on.len(),
        direct_reverse_dependencies: package.reverse_deps.len(),
        total_dependencies: count_unique_dependencies(packages, package_name, false),
        total_reverse_dependencies: count_unique_dependencies(packages, package_name, true),
    })
}

/// Count unique dependencies (forward or reverse) for a package
fn count_unique_dependencies(packages: &[Package], package_name: &str, reverse: bool) -> usize {
    let package_map: HashMap<String, &Package> = packages.iter()
        .map(|p| (p.name.clone(), p))
        .collect();

    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(package_name.to_string());

    while let Some(current_name) = queue.pop_front() {
        if visited.contains(&current_name) {
            continue;
        }
        visited.insert(current_name.clone());

        if let Some(package) = package_map.get(&current_name) {
            let deps = if reverse { &package.reverse_deps } else { &package.depends_on };
            for dep in deps {
                if !visited.contains(dep) {
                    queue.push_back(dep.clone());
                }
            }
        }
    }

    // Subtract 1 to exclude the package itself
    visited.len().saturating_sub(1)
}

/// Statistics about a package's dependencies
#[derive(Debug, Clone)]
pub struct DependencyStats {
    pub direct_dependencies: usize,
    pub direct_reverse_dependencies: usize,
    pub total_dependencies: usize,
    pub total_reverse_dependencies: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::packages::Package;

    fn create_test_packages() -> Vec<Package> {
        vec![
            Package {
                name: "app".to_string(),
                version: "1.0".to_string(),
                size: String::new(),
                explicit: true,
                profile: "default".to_string(),
                machine: "local".to_string(),
                depends_on: vec!["liba".to_string(), "libb".to_string()],
                reverse_deps: vec![],
            },
            Package {
                name: "liba".to_string(),
                version: "1.0".to_string(),
                size: String::new(),
                explicit: false,
                profile: "default".to_string(),
                machine: "local".to_string(),
                depends_on: vec!["libc".to_string()],
                reverse_deps: vec!["app".to_string()],
            },
            Package {
                name: "libb".to_string(),
                version: "1.0".to_string(),
                size: String::new(),
                explicit: false,
                profile: "default".to_string(),
                machine: "local".to_string(),
                depends_on: vec!["libc".to_string()],
                reverse_deps: vec!["app".to_string()],
            },
            Package {
                name: "libc".to_string(),
                version: "1.0".to_string(),
                size: String::new(),
                explicit: false,
                profile: "default".to_string(),
                machine: "local".to_string(),
                depends_on: vec![],
                reverse_deps: vec!["liba".to_string(), "libb".to_string()],
            },
        ]
    }

    #[test]
    fn test_build_forward_dependency_tree() {
        let packages = create_test_packages();
        let tree = build_forward_dependency_tree(&packages, "app", 10).unwrap();

        assert_eq!(tree.package_name, "app");
        assert_eq!(tree.children.len(), 2);

        // Check that liba and libb are children
        let child_names: Vec<String> = tree.children.iter().map(|c| c.package_name.clone()).collect();
        assert!(child_names.contains(&"liba".to_string()));
        assert!(child_names.contains(&"libb".to_string()));
    }

    #[test]
    fn test_build_reverse_dependency_tree() {
        let packages = create_test_packages();
        let tree = build_reverse_dependency_tree(&packages, "libc", 10).unwrap();

        assert_eq!(tree.package_name, "libc");
        assert_eq!(tree.children.len(), 2);

        // Check that liba and libb are children
        let child_names: Vec<String> = tree.children.iter().map(|c| c.package_name.clone()).collect();
        assert!(child_names.contains(&"liba".to_string()));
        assert!(child_names.contains(&"libb".to_string()));
    }

    #[test]
    fn test_flatten_tree() {
        let packages = create_test_packages();
        let tree = build_forward_dependency_tree(&packages, "app", 10).unwrap();
        let lines = flatten_tree(&tree, String::new(), false);

        assert!(lines.len() > 1);
        assert!(lines[0].contains("app"));
    }

    #[test]
    fn test_get_dependency_stats() {
        let packages = create_test_packages();
        let stats = get_dependency_stats(&packages, "app").unwrap();

        assert_eq!(stats.direct_dependencies, 2); // liba, libb
        assert_eq!(stats.direct_reverse_dependencies, 0);
        assert_eq!(stats.total_dependencies, 3); // liba, libb, libc
        assert_eq!(stats.total_reverse_dependencies, 0);
    }
}
