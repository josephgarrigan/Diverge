//! What is in a running container, read once.

use diverge_sdk::shared::filetree::response::{Frame, Node};
use futures_util::StreamExt as _;

use super::Opened;
use crate::content::{self, Found};

/// The container's tree, whole: the provider's snapshot.
pub async fn tree(opened: &Opened) -> Result<Vec<Node>, String> {
    let mut stream = opened.filetree().await?;
    loop {
        match stream.next().await {
            Some(Ok(Frame::Snapshot { children })) => return Ok(children),
            Some(Ok(_)) => continue,
            Some(Err(error)) => return Err(error.to_string()),
            None => return Err("the container's tree was not sent".to_string()),
        }
    }
}

/// What is at `path` in the container.
pub async fn entry_at(opened: &Opened, path: &[String]) -> Result<Found, String> {
    let nodes = tree(opened).await?;
    if path.is_empty() {
        return Ok(Found::Directory(nodes));
    }
    Ok(match content::at(&nodes, path) {
        Some(node @ Node::File { .. }) => Found::File(node.clone()),
        Some(Node::Directory { children, .. }) => Found::Directory(children.clone()),
        Some(Node::Symlink { .. }) | None => Found::Missing,
    })
}
