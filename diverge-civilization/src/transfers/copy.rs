//! The copy itself.

use std::sync::Arc;

use diverge_sdk::civilization::transfer::Destination;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{Fail, Sink, Source};
use crate::civilization::Civilization;
use crate::content::{self, Found};

/// Copy what is at `path` in `source` to `destination`: the
/// destination resolved, and the files found and landed one by one.
///
/// `scope` is the request's, and its end is the copy's. The rules:
///
/// 1. The client's cancel, or its connection gone, ends the copy where
///    it is: the read and the write under way are let go, which
///    cancels each where it runs — the source is read no further, and
///    the file being written is as it was.
/// 2. Files that landed before it stay.
/// 3. The answer is [`Fail::Cancelled`], which nobody is
///    left to read.
pub async fn copy(civilization: &Arc<Civilization>, scope: &ScopeHandle, source: Source, path: &[String], destination: Destination) -> Result<(), Fail> {
    let sink = Sink::resolve(civilization, destination).await?;
    tokio::select! {
        outcome = land(&source, path, &sink) => outcome,
        // Rule 1.
        _ = scope.over() => Err(Fail::Cancelled),
    }
}

/// The files found at the source and landed in the sink.
async fn land(source: &Source, path: &[String], sink: &Sink) -> Result<(), Fail> {
    let files: Vec<Vec<String>> = match source.entry_at(path).await? {
        Found::File(_) => vec![Vec::new()],
        Found::Directory(nodes) => content::files_under(&nodes),
        Found::Missing => return Err(Fail::NotFound),
    };
    let Sink { opened, path: at } = sink;
    let Source(from) = source;
    // Two containers on one provider: the provider copies between
    // them, and nothing passes through here.
    let direct = from.provider() == opened.provider();
    for relative in files {
        let full = joined(path, &relative);
        let destination = joined(at, &relative);
        if direct {
            from.touch();
            opened.touch();
            from.transfer(full, opened.container().to_string(), destination).await.map_err(Fail::Error)?;
            continue;
        }
        let pieces = source.read(&full).await?;
        opened.touch();
        opened.write(destination, pieces).await.map_err(Fail::Error)?;
    }
    Ok(())
}

/// `base` then `relative`.
fn joined(base: &[String], relative: &[String]) -> Vec<String> {
    let mut full = base.to_vec();
    full.extend_from_slice(relative);
    full
}
