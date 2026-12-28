//! The loop over what the caller opens.

use std::sync::Arc;

use super::super::family::{Opened, Runs};
use super::super::run::Run;
use super::{civilization, door, exec, filetree, postgres, read, terminal, transfer, usage, write};
use diverge_sdk::wire::decode::Decode as _;
use diverge_sdk::wire::frame::client::ClientFrame;

/// How a scope stopped being served.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum End {
    /// The caller cancelled, or left.
    Cancelled,
    /// The container is gone.
    Over,
    /// The scope is over: the caller cancelled it, or its connection
    /// ended.
    Gone,
}

/// Serve every channel the caller opens until the scope ends, and say
/// how.
///
/// Each frame off the inbox is one channel the caller opened, and
/// what it asks decides the task: the shared ones here, the family's
/// own through [`Family::serve`](super::super::family::Family::serve).
/// A request that will not decode is
/// finished with nothing — the wire's could-not-serve — and the loop
/// goes on.
///
/// The rules of its end:
///
/// 1. The caller's `Cancel` ends the scope where it arrives, in the
///    wire: the inbox answers `None` and the scope is over, and the
///    loop ends as [`End::Gone`]. No cancel is read here. The same is
///    the caller's connection ending.
/// 2. The container gone ends it as [`End::Over`].
/// 3. Either way the handler tears the run down, and every channel
///    still being served ends with it.
///
/// Raced against [`Run::over`], since both are silent for arbitrarily
/// long, and
/// [`recv_channel_request`](diverge_sdk::wire::server::scope_handle::ScopeHandle::recv_channel_request)
/// is cancel-safe, so the side that loses the race loses nothing.
pub(crate) async fn serve<F: Runs>(run: &Arc<Run>) -> End {
    loop {
        let bytes = tokio::select! {
            received = run.scope.recv_channel_request() => match received {
                Some(bytes) => bytes,
                None => return End::Gone,
            },
            () = run.over.notified() => return End::Over,
            _ = run.scope.over() => return End::Gone,
        };
        let Ok(ClientFrame::ChannelRequest { channel, payload, .. }) = ClientFrame::decode(&bytes) else {
            continue;
        };
        let Ok(request) = F::Request::decode(payload) else {
            run.finish(channel).await;
            continue;
        };
        let run = Arc::clone(run);
        match F::classify(request) {
            Opened::Cancel => return End::Cancelled,
            Opened::Filetree => run.spawn(filetree::filetree::<F>(Arc::clone(&run), channel)).await,
            Opened::Read(path) => run.spawn(read::read::<F>(Arc::clone(&run), channel, path)).await,
            Opened::Exec(command) => run.spawn(exec::exec(Arc::clone(&run), channel, command)).await,
            Opened::TerminalOpen(size) => run.spawn(terminal::open(Arc::clone(&run), channel, size)).await,
            Opened::TerminalAttach(id) => run.spawn(terminal::attach(Arc::clone(&run), channel, id)).await,
            Opened::TerminalStdin(id, bytes) => run.spawn(terminal::stdin(Arc::clone(&run), channel, id, bytes)).await,
            Opened::TerminalResize(id, size) => run.spawn(terminal::resize(Arc::clone(&run), channel, id, size)).await,
            Opened::TerminalClose(id) => run.spawn(terminal::close(Arc::clone(&run), channel, id)).await,
            Opened::MemoryUsage => run.spawn(usage::memory(Arc::clone(&run), channel)).await,
            Opened::DiskUsage => run.spawn(usage::disk(Arc::clone(&run), channel)).await,
            Opened::Frontend(request) => run.spawn(door::door::<F>(Arc::clone(&run), channel, request, door::Door::Frontend)).await,
            Opened::Api(request) => run.spawn(door::door::<F>(Arc::clone(&run), channel, request, door::Door::Api)).await,
            Opened::Write { write_id, path } => {
                run.spawn(write::write::<F>(Arc::clone(&run), channel, write_id, path)).await
            }
            Opened::Transfer { path, id, destination } => {
                run.spawn(transfer::transfer::<F>(Arc::clone(&run), channel, path, id, destination)).await
            }
            Opened::Civilization(connection_id) => {
                run.spawn(civilization::civilization(Arc::clone(&run), channel, connection_id)).await
            }
            Opened::Postgres(connection_id) => {
                run.spawn(postgres::postgres(Arc::clone(&run), channel, connection_id)).await
            }
            Opened::Exchange(exchange) => run.spawn(F::serve(Arc::clone(&run), channel, exchange)).await,
            Opened::ChannelCancel => run.finish(channel).await,
        }
    }
}
