//! One caller's MCP session to the tool container's server.

use std::sync::Arc;
use std::time::Duration;

use diverge_sdk::shared::mcp::attest_request;
use diverge_sdk::shared::mcp::attestation::Caller;
use rmcp::model::{ClientConfig, ClientResult, ServerNotification, ServerRequest, SubscriptionFilter};
use rmcp::service::{NotificationContext, RequestContext, RunningService, Subscription};
use rmcp::{ErrorData, RoleClient, Service};
use tokio::sync::{Mutex, broadcast, watch};

use super::{refused, url, version};

/// How many notifications a slow notifications channel may fall
/// behind before it loses the oldest. A subscriber that lags goes on;
/// nothing waits on it.
const NOTIFICATIONS_CAPACITY: usize = 256;

/// One caller's session: its client, dialled when first needed and
/// re-dialled when its transport has died, until the session is
/// closed; and what the server sends on it.
pub struct Session {
    caller: watch::Sender<Caller>,
    running: Mutex<Running>,
    notifications: broadcast::Sender<ServerNotification>,
}

/// The client a session holds, and whether the session is closed —
/// one lock, so a dial and a close never cross.
struct Running {
    client: Option<Arc<RunningService<RoleClient, Handler>>>,
    closed: bool,
}

impl Session {
    /// The caller's session, not yet dialled.
    pub fn new(caller: Caller) -> Self {
        let (notifications, _) = broadcast::channel(NOTIFICATIONS_CAPACITY);
        Session {
            caller: watch::channel(caller).0,
            running: Mutex::new(Running {
                client: None,
                closed: false,
            }),
            notifications,
        }
    }

    /// Who the caller is, as the exchange just come names it: what
    /// everything the session sends states from here on. The session's
    /// key is the caller's still; what may differ is an agent's name,
    /// which changes while its session is open.
    pub fn says(&self, caller: &Caller) {
        self.caller.send_if_modified(|held| {
            let changed = held != caller;
            if changed {
                *held = caller.clone();
            }
            changed
        });
    }

    /// The live client: the one held, or a fresh dial — on the
    /// protocol version [`version`] chooses, its listen stream pumped
    /// into the session's notifications where it has one — when none is
    /// held or the held one's transport is gone. A dial that fails is the
    /// exchange's error, and nothing is held. A closed session dials
    /// nothing: every exchange on it is refused.
    pub async fn client(&self) -> Result<Arc<RunningService<RoleClient, Handler>>, ErrorData> {
        let mut running = self.running.lock().await;
        if running.closed {
            return Err(refused("the session was closed".to_string()));
        }
        if let Some(client) = running.client.as_ref()
            && !client.is_transport_closed()
        {
            return Ok(Arc::clone(client));
        }
        let caller = self.caller.subscribe();
        let handler = Handler {
            caller: caller.clone(),
            notifications: self.notifications.clone(),
        };
        let dialled = version::dial(&url(), handler, Some(&caller)).await.map_err(refused)?;
        let client = Arc::new(dialled.client);
        if let Some((subscription, filter)) = dialled.listening {
            tokio::spawn(pump(Arc::clone(&client), subscription, filter, self.notifications.clone()));
        }
        running.client = Some(Arc::clone(&client));
        Ok(client)
    }

    /// Close the session: the client held, if any, is cancelled — its
    /// service ended and its transport with it, whoever still holds
    /// it — and dropped, and nothing is dialled on the session again.
    /// Idempotent.
    pub async fn close(&self) {
        let mut running = self.running.lock().await;
        running.closed = true;
        if let Some(client) = running.client.take() {
            client.cancellation_token().cancel();
        }
    }

    /// Whether nothing of the session's is live: no client held, or
    /// one whose transport is gone. `None` when the session is in use
    /// — its lock held — and so not idle in any sense.
    pub fn idle(&self) -> Option<bool> {
        let running = self.running.try_lock().ok()?;
        Some(running.client.as_ref().is_none_or(|client| client.is_transport_closed()))
    }

    /// Everything the server says on this session from now on.
    pub fn subscribe(&self) -> broadcast::Receiver<ServerNotification> {
        self.notifications.subscribe()
    }
}

/// The first wait before a listen stream that ended is opened again,
/// and the longest.
const RELISTEN: (Duration, Duration) = (Duration::from_secs(1), Duration::from_secs(30));

/// A 2026-07-28 session's listen stream, into the session's
/// notifications, for as long as the client lives: one that ends while
/// the client is alive is opened again, backing off.
async fn pump(
    client: Arc<RunningService<RoleClient, Handler>>,
    mut subscription: Subscription,
    filter: SubscriptionFilter,
    notifications: broadcast::Sender<ServerNotification>,
) {
    let mut wait = RELISTEN.0;
    loop {
        while let Ok(Some(notification)) = subscription.next().await {
            let _ = notifications.send(notification);
            wait = RELISTEN.0;
        }
        loop {
            if client.is_transport_closed() {
                return;
            }
            tokio::time::sleep(wait).await;
            wait = (wait * 2).min(RELISTEN.1);
            if let Ok(again) = client.listen(filter.clone()).await {
                subscription = again;
                break;
            }
        }
    }
}

/// The client's own side: it introduces the caller, answers the
/// server's ping and nothing else, and hands every notification to
/// whoever subscribed to this session.
#[derive(Clone)]
pub struct Handler {
    caller: watch::Receiver<Caller>,
    notifications: broadcast::Sender<ServerNotification>,
}

impl Service<RoleClient> for Handler {
    async fn handle_request(
        &self,
        request: ServerRequest,
        _context: RequestContext<RoleClient>,
    ) -> Result<ClientResult, ErrorData> {
        match request {
            ServerRequest::PingRequest(_) => Ok(ClientResult::empty(())),
            _ => Err(ErrorData::internal_error(
                "the proxy answers no server request but ping",
                None,
            )),
        }
    }

    async fn handle_notification(
        &self,
        notification: ServerNotification,
        _context: NotificationContext<RoleClient>,
    ) -> Result<(), ErrorData> {
        // Nobody listening is not a failure: a notification with no
        // subscriber is simply not heard.
        let _ = self.notifications.send(notification);
        Ok(())
    }

    /// The `initialize` a legacy session opens with: 2025-11-25 (rule 4
    /// of [`version`]), the caller under `_meta`, as the civilization attested
    /// it. The session's transport stamps the same caller on every
    /// request and notification it sends, this one among them, on
    /// either version: see [`Attesting`](super::Attesting).
    fn get_info(&self) -> ClientConfig {
        let mut info = ClientConfig::default().with_protocol_version(version::LEGACY);
        attest_request(&mut info, &*self.caller.borrow());
        info
    }
}
