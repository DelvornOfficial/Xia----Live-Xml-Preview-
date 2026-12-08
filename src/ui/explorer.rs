//! Collapsible folder tree & file management for Xia Project Explorer.

use std::fs;
use std::path::{Path, PathBuf};

/// A node in the collapsible project explorer tree.
#[derive(Clone)]
pub enum TreeNode {
    Dir {
        name: String,
        children: Vec<TreeNode>,
    },
    File {
        name: String,
        path: PathBuf,
    },
}

/// Builds a sorted [`TreeNode::Dir`] tree from a real folder on disk (skips `target` and `.git`).
pub fn scan_dir(path: &Path, depth: usize) -> Option<TreeNode> {
    if depth > 5 || !path.is_dir() {
        return None;
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());

    let Ok(entries) = fs::read_dir(path) else {
        return None;
    };

    let mut dirs = Vec::new();
    let mut files = Vec::new();

    for entry in entries.flatten() {
        let p = entry.path();
        let fname = entry.file_name().to_string_lossy().into_owned();
        if fname.starts_with('.') || fname == "target" {
            continue;
        }
        if p.is_dir() {
            if let Some(sub) = scan_dir(&p, depth + 1) {
                dirs.push(sub);
            }
        } else {
            files.push(TreeNode::File { name: fname, path: p });
        }
    }

    dirs.sort_by(|a, b| node_name(a).cmp(node_name(b)));
    files.sort_by(|a, b| node_name(a).cmp(node_name(b)));
    dirs.extend(files);

    Some(TreeNode::Dir {
        name,
        children: dirs,
    })
}

fn node_name(node: &TreeNode) -> &str {
    match node {
        TreeNode::Dir { name, .. } | TreeNode::File { name, .. } => name,
    }
}
