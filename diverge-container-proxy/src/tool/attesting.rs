//! A caller's session transport, every message it sends attested.

use std::future::Future;

use diverge_sdk::shared::mcp::attest;
use diverge_sdk::shared::mcp::attestation::Caller;
use rmcp::RoleClient;
use rmcp::model::{ClientRequest, GetMeta as _, JsonRpcMessage, RequestParamsMeta};
use rmcp::service::{RxJsonRpcMessage, TxJsonRpcMessage};
use rmcp::transport::Transport;
use tokio::sync::watch;

/// The transport of one caller's session to the tool's server, which
/// stamps that caller on everything the proxy sends on it. The rules:
///
/// 1. **Every request and every notification.** Each one the session
///    sends — `server/discover`, `initialize`, `subscriptions/listen`,
///    the four exchanges, `notifications/initialized`,
///    `notifications/cancelled`, whatever rmcp itself sends — carries
///    the caller under `diverge.network` in its `_meta`, set in place
///    of whatever was there, every other member kept. It is the caller
///    as the session has it at the moment of the sending: see
///    [`Session::says`](super::Session::says).
/// 2. **Nothing added.** The stamp goes on what is sent already: no
///    request, notification or member is sent for it.
/// 3. **An answer is not stamped.** What the proxy answers the
///    server — the result of a ping, an error — is no request of the
///    caller's, and goes as it is.
/// 4. **What comes back is untouched.**
/// 5. **The caller's progress token, and no other.** rmcp puts a
///    `progressToken` of its own on every request, over the caller's.
///    A call or a read that came with one leaves with that one — it was
///    [`kept`](keep_progress) aside — so the server's progress names
///    the call the caller knows; a request that came with none leaves
///    with none, and no progress is asked for that nobody hears.
pub struct Attesting<T> {
    inner: T,
    caller: watch::Receiver<Caller>,
}

/// The member of `_meta` a request's progress token is.
const PROGRESS: &str = "progressToken";

/// Where a caller's token is kept while rmcp has the request: a member
/// of `_meta` that never leaves the proxy.
const KEPT: &str = "diverge.network/progressToken";

/// `params`' progress token, where it has one, set aside for rule 5 of
/// [`Attesting`].
pub fn keep_progress<P: RequestParamsMeta>(params: &mut P) {
    if let Some(meta) = params.meta_mut()
        && let Some(token) = meta.0.shift_remove(PROGRESS)
    {
        meta.0.insert(KEPT.to_string(), token);
    }
}

/// The token [`keep_progress`] set aside, taken out again.
fn kept<P: RequestParamsMeta>(params: &mut P) -> Option<serde_json::Value> {
    params.meta_mut().as_mut()?.0.shift_remove(KEPT)
}

impl<T> Attesting<T> {
    /// `inner`, every message sent on it stamped with what
    /// `caller` is then.
    pub fn new(inner: T, caller: &watch::Receiver<Caller>) -> Self {
        Attesting { inner, caller: caller.clone() }
    }
}

impl<T: Transport<RoleClient>> Transport<RoleClient> for Attesting<T> {
    type Error = T::Error;

    fn send(&mut self, mut item: TxJsonRpcMessage<RoleClient>) -> impl Future<Output = Result<(), Self::Error>> + Send + 'static {
        match &mut item {
            // Rules 1 and 5.
            JsonRpcMessage::Request(request) => {
                // The caller's `_meta` is its params', and rmcp's own is
                // beside them until both are written as one.
                let kept = match &mut request.request {
                    ClientRequest::CallToolRequest(call) => kept(&mut call.params),
                    ClientRequest::ReadResourceRequest(read) => kept(&mut read.params),
                    _ => None,
                };
                let meta = &mut request.request.get_meta_mut().0;
                attest(meta, &*self.caller.borrow());
                match kept {
                    Some(token) => meta.insert(PROGRESS.to_string(), token),
                    None => meta.shift_remove(PROGRESS),
                };
            }
            JsonRpcMessage::Notification(notification) => attest(&mut notification.notification.get_meta_mut().0, &*self.caller.borrow()),
            // Rule 3.
            JsonRpcMessage::Response(_) | JsonRpcMessage::Error(_) => {}
        }
        self.inner.send(item)
    }

    fn receive(&mut self) -> impl Future<Output = Option<RxJsonRpcMessage<RoleClient>>> + Send {
        self.inner.receive()
    }

    fn close(&mut self) -> impl Future<Output = Result<(), Self::Error>> + Send {
        self.inner.close()
    }
}
