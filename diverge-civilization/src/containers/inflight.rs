//! A count of what is in progress on a run, watched: the exchanges
//! in flight for an agent or into a tool, the uses in progress on a
//! container, the holds on a tool.

use std::sync::Arc;
use std::time::Instant;

use tokio::sync::watch;

/// How many of one thing are in progress now, kept as a watch so an
/// idle clock sees every change. An agent's run has one for the MCP
/// exchanges being answered for it — a list, a call, a read its
/// own container asked for, and no other — and one for the uses in
/// progress on its container; a tool's run has the same two, into it
/// and on it; and a tool's [`Holds`](super::Holds) have one for the
/// agents it is served to that hold their tools now, and its run one
/// for its own open civilization scopes.
///
/// Why an agent's exchanges are one of the two things that make it
/// active: a loop that has said its last chunk may still be waiting
/// on a long tool call, and a tool answering is a tool in use; the
/// agent is not idle until nothing is in flight.
#[derive(Debug)]
pub struct Inflight {
    count: watch::Sender<usize>,
}

impl Default for Inflight {
    fn default() -> Self {
        Inflight::new()
    }
}

impl Inflight {
    /// Nothing in flight.
    pub fn new() -> Self {
        Inflight {
            count: watch::channel(0).0,
        }
    }

    /// One exchange begins: counted in until the guard is dropped,
    /// which counts it out — at its answer, or at its future's end
    /// however that comes.
    pub fn enter(self: &Arc<Self>) -> Guard {
        self.count.send_modify(|count| *count += 1);
        Guard {
            inflight: Arc::clone(self),
        }
    }

    /// One use begins — a watch, a download, an upload, a transfer,
    /// a command, a terminal on the container, a frontend request or
    /// an API request on a tool's — counted in until the [`Use`] is
    /// dropped, which first touches the run through `touched`, so that
    /// its idle clock counts from the use's end.
    pub fn enter_use(self: &Arc<Self>, touched: watch::Sender<Instant>) -> Use {
        Use { touched, _guard: self.enter() }
    }

    /// Whether anything is in flight now.
    pub fn is_busy(&self) -> bool {
        *self.count.borrow() > 0
    }

    /// Every change of the count from now on.
    pub fn subscribe(&self) -> watch::Receiver<usize> {
        self.count.subscribe()
    }
}

/// One exchange in flight; dropping it is the exchange over.
#[derive(Debug)]
pub struct Guard {
    inflight: Arc<Inflight>,
}

/// One file use in progress. Dropping it touches the run, and only
/// then counts the use out: the idle clock reads the touch when it
/// sees the count change, so its countdown begins at the use's end.
#[derive(Debug)]
pub struct Use {
    touched: watch::Sender<Instant>,
    _guard: Guard,
}

impl Drop for Use {
    fn drop(&mut self) {
        self.touched.send_replace(Instant::now());
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        self.inflight.count.send_modify(|count| *count = count.saturating_sub(1));
    }
}
