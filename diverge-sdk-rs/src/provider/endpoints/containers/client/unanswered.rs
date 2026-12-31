//! A run asked for and not answered yet.

use crate::wire::client::handle::Handle;

/// The scope of a run whose first answer has not come, which nobody
/// else can end: no handle of it was handed out. Dropped so — the
/// caller stopped waiting, or this end cannot place what came — the
/// run's cancel is sent, on a task of its own since a drop cannot
/// wait, and the provider stops what it was bringing up.
/// [`answered`](Self::answered) is the scope having its handle, or
/// being over.
pub(crate) struct Unanswered {
    /// The connection, the scope, and the family's cancel; [`None`]
    /// once answered.
    cancel: Option<(Handle, u32, Vec<u8>)>,
}

impl Unanswered {
    /// The run on `scope`, ended by `cancel`.
    pub(crate) fn new(handle: Handle, scope: u32, cancel: Vec<u8>) -> Self {
        Unanswered { cancel: Some((handle, scope, cancel)) }
    }

    /// The run was answered: nothing is sent.
    pub(crate) fn answered(mut self) {
        self.cancel = None;
    }
}

impl Drop for Unanswered {
    fn drop(&mut self) {
        if let Some((handle, scope, cancel)) = self.cancel.take()
            && let Ok(runtime) = tokio::runtime::Handle::try_current()
        {
            runtime.spawn(async move {
                let _ = handle.send_channel_request(scope, &cancel).await;
            });
        }
    }
}
