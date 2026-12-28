//! A tree already walked, and what is at a path in it.

use diverge_sdk::shared::filetree::response::Node;

/// What is at a path.
#[derive(Debug, Clone, PartialEq)]
pub enum Found {
    /// A file: its node.
    File(Node),
    /// A directory: its entries.
    Directory(Vec<Node>),
    /// Nothing, or a symlink, which is neither.
    Missing,
}

/// The entry named among `nodes`, as what is at a path.
pub fn found(nodes: &[Node], name: &str) -> Found {
    match nodes.iter().find(|node| name_of(node) == name) {
        Some(Node::File { .. }) => Found::File(nodes.iter().find(|node| name_of(node) == name).cloned().unwrap_or(Node::File {
            name: name.to_string(),
            size: None,
            created_at: None,
            modified_at: None,
        })),
        Some(Node::Directory { children, .. }) => Found::Directory(children.clone()),
        Some(Node::Symlink { .. }) | None => Found::Missing,
    }
}

/// What is at `path` within a tree already walked: the root's entries
/// for an empty path, descending by name.
pub fn at<'a>(nodes: &'a [Node], path: &[String]) -> Option<&'a Node> {
    let (first, rest) = path.split_first()?;
    let node = nodes.iter().find(|node| name_of(node) == first)?;
    if rest.is_empty() {
        return Some(node);
    }
    match node {
        Node::Directory { children, .. } => at(children, rest),
        _ => None,
    }
}

/// Every file under `nodes`, by its path relative to them, in
/// bytewise order of the joined path; symlinks are not files.
pub fn files_under(nodes: &[Node]) -> Vec<Vec<String>> {
    let mut files = Vec::new();
    let mut prefix = Vec::new();
    walk(nodes, &mut prefix, &mut files);
    files.sort_by(|a, b| a.join("/").as_bytes().cmp(b.join("/").as_bytes()));
    files
}

/// The walk under `files_under`.
fn walk(nodes: &[Node], prefix: &mut Vec<String>, files: &mut Vec<Vec<String>>) {
    for node in nodes {
        match node {
            Node::File { name, .. } => {
                let mut path = prefix.clone();
                path.push(name.clone());
                files.push(path);
            }
            Node::Directory { name, children, .. } => {
                prefix.push(name.clone());
                walk(children, prefix, files);
                prefix.pop();
            }
            Node::Symlink { .. } => {}
        }
    }
}

/// A node's name, whichever it is.
pub fn name_of(node: &Node) -> &str {
    match node {
        Node::File { name, .. } | Node::Directory { name, .. } | Node::Symlink { name, .. } => name,
    }
}
