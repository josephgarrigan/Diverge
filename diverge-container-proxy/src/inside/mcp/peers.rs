//! Every MCP session the proxy is serving, as broadcast targets.

use std::collections::HashMap;

use rmcp::RoleServer;
use rmcp::model::{NumberOrString, ProgressToken, ServerNotification};
use rmcp::service::{Peer, SubscriptionSendError, SubscriptionSink};
use tokio::sync::Mutex;

/// The live sessions' peers, the open listen streams' sinks, and the
/// calls in flight that asked for progress, each keyed by an id minted
/// at registration.
///
/// The proxy never closes a session's stream, it merely stops
/// addressing one that is provably gone. The rules:
///
/// 1. A session of a protocol version with `initialize` (2025-11-25
///    and before) enters when it initializes, as a peer.
/// 2. A client of 2026-07-28, which has no session, enters by opening
///    a `subscriptions/listen` stream, as that stream's sink; it
///    leaves when the stream ends.
/// 3. Every registration first drops each peer whose transport has
///    closed — its session ended, rmcp's own table having let it go
///    (see `main`) — so what is held is the live sessions and those
///    that ended since the last registration or round, never every
///    session ever seen.
/// 4. Every broadcast round addresses only peers whose transport is
///    open, and drops the rest.
/// 5. A peer whose send failed is dropped after the round, and so is a
///    sink whose stream has closed. A sink that refuses a notification
///    it was never meant to carry (progress, logging, anything but the
///    list changes it accepted) is kept: those belong on a request, not
///    on a listen stream.
/// 6. **Progress goes to the call it is about.** A call or a read in
///    flight that carried a `progressToken` is registered under a
///    token minted here, which it is sent on with in place of its own:
///    each client picks its tokens, and two in one container pick the
///    same. It is registered by its request's own peer, which writes to
///    that request's own response whichever version the client speaks.
///    Progress with a registered token goes there alone, under the
///    client's own token again; progress with no registered token is
///    broadcast as everything else.
///
/// There is nothing else here: no per-session state, no queue, no
/// replay. A notification is shipped to whoever is registered at the
/// moment it arrives, once.
pub struct Peers {
    inner: Mutex<Registry>,
}

struct Registry {
    peers: HashMap<u64, Peer<RoleServer>>,
    sinks: HashMap<u64, SubscriptionSink>,
    /// By the token minted for the call: its peer, and its own token.
    calls: HashMap<ProgressToken, (Peer<RoleServer>, ProgressToken)>,
    /// The next id. Counted here, under the same lock that uses it.
    next: u64,
}

impl Registry {
    fn mint(&mut self) -> u64 {
        let id = self.next;
        self.next += 1;
        id
    }
}

impl Peers {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Registry {
                peers: HashMap::new(),
                sinks: HashMap::new(),
                calls: HashMap::new(),
                next: 0,
            }),
        }
    }

    /// Register a session's peer, the ended ones dropped first (rules 1
    /// and 3). From here on it receives every broadcast until its
    /// session ends or a send to it fails.
    pub async fn insert(&self, peer: Peer<RoleServer>) {
        let mut registry = self.inner.lock().await;
        registry.peers.retain(|_, held| !held.is_transport_closed());
        let id = registry.mint();
        registry.peers.insert(id, peer);
    }

    /// Register a listen stream's sink (rule 2): its id, to let it go
    /// by when the stream ends.
    pub async fn listen(&self, sink: SubscriptionSink) -> u64 {
        let mut registry = self.inner.lock().await;
        let id = registry.mint();
        registry.sinks.insert(id, sink);
        id
    }

    /// A listen stream ended: its sink is let go (rule 2).
    pub async fn unlisten(&self, id: u64) {
        self.inner.lock().await.sinks.remove(&id);
    }

    /// A call or read in flight, its progress sent to its own request
    /// (rule 6) until it ends: the token to send it on with. Nothing is
    /// registered without a token.
    pub async fn call(&self, token: Option<ProgressToken>, peer: Peer<RoleServer>) -> Option<ProgressToken> {
        let own = token?;
        let mut registry = self.inner.lock().await;
        let minted = ProgressToken(NumberOrString::Number(registry.mint() as i64));
        registry.calls.insert(minted.clone(), (peer, own));
        Some(minted)
    }

    /// The call sent on with `token` ended (rule 6).
    pub async fn called(&self, token: Option<ProgressToken>) {
        if let Some(token) = token {
            self.inner.lock().await.calls.remove(&token);
        }
    }

    /// Ship one notification to every registered peer and sink, once;
    /// or progress, to the call it is about (rule 6).
    ///
    /// The sends run concurrently ACROSS targets and are awaited, so a
    /// single notification is one round of fan-out and per-target order
    /// is the order of the broadcasts — the resident stream calls this
    /// one notification at a time. The trade is stated where it is
    /// made: a stalled session stalls the round, which in a container
    /// serving one agent is a corner accepted rather than a queue
    /// grown.
    ///
    /// A peer whose transport closed is dropped before the round (rule
    /// 4), and one whose send failed, or a sink whose stream closed, is
    /// removed after it (rule 5): either way there is nobody behind it
    /// to address. Removal after the round is by id, so a registration
    /// that happened during the round is untouched.
    pub async fn broadcast(&self, mut notification: ServerNotification) {
        let (peers, sinks) = {
            let mut registry = self.inner.lock().await;
            if let ServerNotification::ProgressNotification(progress) = &mut notification
                && let Some((peer, own)) = registry.calls.get(&progress.params.progress_token).cloned()
            {
                drop(registry);
                progress.params.progress_token = own;
                let _ = peer.send_notification(notification).await;
                return;
            }
            registry.peers.retain(|_, held| !held.is_transport_closed());
            let peers: Vec<(u64, Peer<RoleServer>)> = registry.peers.iter().map(|(id, peer)| (*id, peer.clone())).collect();
            let sinks: Vec<(u64, SubscriptionSink)> = registry.sinks.iter().map(|(id, sink)| (*id, sink.clone())).collect();
            (peers, sinks)
        };
        if peers.is_empty() && sinks.is_empty() {
            return;
        }

        let to_peers = peers.into_iter().map(|(id, peer)| {
            let notification = notification.clone();
            async move {
                match peer.send_notification(notification).await {
                    Ok(()) => None,
                    Err(_) => Some(id),
                }
            }
        });
        let to_sinks = sinks.into_iter().map(|(id, sink)| {
            let notification = notification.clone();
            async move { closed(sink.send(notification).await).then_some(id) }
        });
        let (failed_peers, closed_sinks) = futures_util::future::join(futures_util::future::join_all(to_peers), futures_util::future::join_all(to_sinks)).await;
        let failed_peers: Vec<u64> = failed_peers.into_iter().flatten().collect();
        let closed_sinks: Vec<u64> = closed_sinks.into_iter().flatten().collect();

        if !failed_peers.is_empty() || !closed_sinks.is_empty() {
            let mut registry = self.inner.lock().await;
            for id in failed_peers {
                registry.peers.remove(&id);
            }
            for id in closed_sinks {
                registry.sinks.remove(&id);
            }
        }
    }
}

/// Whether a sink's send says its stream is gone (rule 5). A refusal of
/// a notification the stream does not carry is not that.
fn closed(sent: Result<(), SubscriptionSendError>) -> bool {
    match sent {
        Ok(()) => false,
        Err(SubscriptionSendError::UnsupportedNotification(_) | SubscriptionSendError::NotificationNotAccepted(_)) => false,
        Err(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_closed_stream_lets_a_sink_go() {
        assert!(!closed(Ok(())));
        assert!(!closed(Err(SubscriptionSendError::UnsupportedNotification("notifications/progress"))));
        assert!(!closed(Err(SubscriptionSendError::NotificationNotAccepted("notifications/resources/updated"))));
        assert!(closed(Err(SubscriptionSendError::SubscriptionClosed)));
    }
}
