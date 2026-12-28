//! The one channel a client opens on a streaming scope: cancel.

use diverge_sdk::wire::frame::client::ClientFrame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

/// Resolves when the scope is over: the client cancelled it, or its
/// connection is gone. The rules:
///
/// 1. The cancel is acted on where it arrives, in the wire, and is
///    never read here: what tells of it is the scope's inbox closing.
/// 2. A channel request that does arrive is one the scope has none
///    of, and is finished with nothing: the wire's could-not-serve.
/// 3. A watch waiting on this ends with its client, and lets go of
///    the container it watches (a watch is a file use).
pub async fn cancelled(scope: &ScopeHandle) {
    loop {
        let Some(bytes) = scope.recv_channel_request().await else {
            return;
        };
        if let Ok(ClientFrame::ChannelRequest { channel, .. }) = ClientFrame::decode(&bytes) {
            scope.send_channel_response_finish(channel).await;
        }
    }
}
