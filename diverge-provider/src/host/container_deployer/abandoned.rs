//! Work a request may leave part way, done to its end all the same.

use std::future::Future;
use std::sync::{Arc, Weak};

use tokio::sync::oneshot;

use super::{Container, Error};
use crate::protocol::container::Container as _;

/// Do `work` on a task of its own, and wait for what it comes to.
///
/// A request ends with its caller: the connection gone, its future is
/// dropped where it stands. Dropped in the middle of a `podman run`, a
/// container would come up that nothing knows of and nothing removes,
/// with what it holds given back already, and an image counted as in
/// use would be so for good. The rules:
///
/// 1. The work goes on to its end whether or not anybody waits for it.
///    It is handed the [`Waited`] that says whether anybody does, and
///    may end early between two steps of its own, having undone them.
/// 2. What it comes to is the waiter's, where there is one still.
/// 3. With no waiter it is dropped, there: what must be undone says so
///    by its own drop, as [`Unclaimed`] does.
/// 4. Work that panicked is [`Error::Unfinished`].
pub(super) async fn to_the_end<T, F>(work: impl FnOnce(Waited) -> F) -> Result<T, Error>
where
    T: Send + 'static,
    F: Future<Output = Result<T, Error>> + Send + 'static,
{
    let (said, waiting) = oneshot::channel();
    let here = Arc::new(());
    let work = work(Waited(Arc::downgrade(&here)));
    tokio::spawn(async move {
        let _ = said.send(work.await);
    });
    let done = waiting.await.unwrap_or(Err(Error::Unfinished));
    // Held until here: what says that somebody waits.
    drop(here);
    done
}

/// Whether what a work comes to is waited for still.
#[derive(Debug)]
pub(super) struct Waited(Weak<()>);

impl Waited {
    /// Nothing while it is; else [`Error::Unfinished`], for a work that
    /// ends here because nobody would have what it makes.
    pub(super) fn still(&self) -> Result<(), Error> {
        match self.0.strong_count() {
            0 => Err(Error::Unfinished),
            _ => Ok(()),
        }
    }
}

/// A container started, until whoever asked for it has it: one that is
/// dropped unclaimed is stopped, on a task of its own.
#[derive(Debug)]
pub(super) struct Unclaimed(Option<Container>);

impl Unclaimed {
    /// `container`, to be claimed.
    pub(super) fn new(container: Container) -> Unclaimed {
        Unclaimed(Some(container))
    }

    /// The container, which is the caller's to stop from here on.
    pub(super) fn claim(mut self) -> Option<Container> {
        self.0.take()
    }
}

impl Drop for Unclaimed {
    fn drop(&mut self) {
        if let Some(container) = self.0.take()
            && let Ok(runtime) = tokio::runtime::Handle::try_current()
        {
            runtime.spawn(async move { container.stop().await });
        }
    }
}
