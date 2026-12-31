//! One question, the files out of a container, written
//! under a local path.

use std::collections::HashMap;
use std::io;
use std::path::{Component, Path, PathBuf};

use bytes::Bytes;
use diverge_sdk::civilization::client::stream::{ExecuteStream, OpenError};
use diverge_sdk::wire::client::handle::Handle;
use futures_util::StreamExt as _;
use serde::Serialize;
use tokio::io::AsyncWriteExt as _;

use super::exchange;
use crate::run::{Emitter, Error};

/// A download's request: what its endpoint's executor yields, one
/// implementation per endpoint.
pub trait Download {
    /// The stream's item: a chunk, or one of the answers.
    type Item: Downloaded + Unpin;
    /// Why an item could not be read.
    type Failure: std::error::Error + Send + Sync + Unpin + 'static;
    /// The request put: the endpoint's own `execute`.
    fn execute(
        &self,
        handle: &Handle,
    ) -> impl Future<
        Output = Result<ExecuteStream<Self::Item, Self::Failure>, OpenError<serde_json::Error>>,
    > + Send;
}

/// A download's item: a chunk, taken apart, or an answer printed as
/// it is.
pub trait Downloaded {
    /// The answer the item is when it is no chunk: the three every
    /// download has.
    type Answer: Serialize;
    /// The chunk's path and body, or the answer the item is when it is
    /// no chunk.
    fn chunk(self) -> Result<(Vec<String>, Bytes), Self::Answer>;
}

/// What a download leaf prints, one line: an answer of the civilization's,
/// `A`, as it comes, or — once the stream has finished — one file
/// written, its path and its size. Untagged, so the line is the one
/// or the other as it is: `"not_found"`, `{"error":…}`,
/// `{"path":[…],"bytes":N}`.
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(untagged)]
pub enum Line<A> {
    /// An answer that is no chunk: the endpoint's own, see
    /// [`Answer`](super::Answer) for the three every download has.
    Answer(A),
    /// One file written under the local path.
    Written {
        /// The file's path, as components, as the civilization named it.
        path: Vec<String>,
        /// How many bytes it holds.
        bytes: u64,
    },
}

/// The request put, every chunk appended to its file under `into` —
/// `into` itself for the one file of a file download, `into/<path>`
/// for each file of a directory's, every parent made, each file
/// truncated at its first chunk, and only the file being written held
/// open, however many there are — every other answer emitted as it
/// comes, and, once the stream has finished, one line per file
/// written: its path and its size — each a [`Line`].
pub async fn download<Q: Download>(
    handle: &Handle,
    request: &Q,
    into: &Path,
    emitter: &mut Emitter,
) -> Result<(), Error> {
    let mut items = request.execute(handle).await.map_err(exchange::open)?;
    let mut written: Vec<(Vec<String>, u64)> = Vec::new();
    // Where each file is in `written`, and the one that is open.
    let mut places: HashMap<Vec<String>, usize> = HashMap::new();
    let mut open: Option<(usize, tokio::fs::File, PathBuf)> = None;
    let mut answered = false;
    while let Some(item) = items.next().await {
        let item = item.map_err(|error| exchange::broken(error, answered))?;
        answered = true;
        let (path, body) = match item.chunk() {
            Ok(chunk) => chunk,
            Err(answer) => {
                emitter.emit(&Line::Answer(answer)).await?;
                continue;
            }
        };
        let place = places.get(&path).copied();
        if open.is_none() || open.as_ref().map(|(at, _, _)| *at) != place {
            finish(open.take()).await?;
            let local = local(into, &path)?;
            let failed = |source| Error::Io { path: local.clone(), source };
            let (at, file) = match place {
                // Its chunks went on after another file's.
                Some(at) => (at, tokio::fs::OpenOptions::new().append(true).open(&local).await.map_err(failed)?),
                None => {
                    if let Some(parent) = local.parent() {
                        tokio::fs::create_dir_all(parent)
                            .await
                            .map_err(|source| Error::Io {
                                path: parent.to_path_buf(),
                                source,
                            })?;
                    }
                    let file = tokio::fs::File::create(&local).await.map_err(failed)?;
                    written.push((path.clone(), 0));
                    places.insert(path, written.len() - 1);
                    (written.len() - 1, file)
                }
            };
            open = Some((at, file, local));
        }
        if let Some((at, file, local)) = &mut open {
            file.write_all(&body).await.map_err(|source| Error::Io { path: local.clone(), source })?;
            written[*at].1 += body.len() as u64;
        }
    }
    finish(open.take()).await?;
    for (path, bytes) in written {
        emitter
            .emit(&Line::<<Q::Item as Downloaded>::Answer>::Written { path, bytes })
            .await?;
    }
    Ok(())
}

/// The file written whole: the last write waited for, whose failure is
/// told here or never, and the file closed.
async fn finish(open: Option<(usize, tokio::fs::File, PathBuf)>) -> Result<(), Error> {
    if let Some((_, mut file, path)) = open {
        file.flush().await.map_err(|source| Error::Io { path, source })?;
    }
    Ok(())
}

/// Where a chunk's file lands: `into` itself for the empty path,
/// else [`beneath`] it.
fn local(into: &Path, path: &[String]) -> Result<PathBuf, Error> {
    beneath(into, path.iter().map(String::as_str)).map_err(|source| Error::Io { path: into.to_path_buf(), source })
}

/// `root` joined with every one of `components`, each of which the
/// civilization named: a component that is not one plain name on this
/// system — `..`, a root, a drive, one holding a separator — is refused
/// and never obeyed, so nothing beyond `root` is read or written.
pub(super) fn beneath<'a>(root: &Path, components: impl Iterator<Item = &'a str>) -> io::Result<PathBuf> {
    let mut path = root.to_path_buf();
    for component in components {
        let mut parts = Path::new(component).components();
        match (parts.next(), parts.next()) {
            (Some(Component::Normal(name)), None) if name == component => path.push(name),
            _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("{component:?} cannot be a file's name here"))),
        }
    }
    Ok(path)
}
