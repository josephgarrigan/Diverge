//! One connection, served whole.

use crate::log::Log;
use std::fmt;
use std::net::IpAddr;
use std::sync::Arc;

use futures_util::StreamExt as _;

use diverge_sdk::provider::endpoints::info::server::response::Capabilities;
use super::capacity_reporter::CapacityReporter;
use super::container_deployer::ContainerDeployer;
use super::directory::Directory;
use super::exposures::Exposures;
use super::generations::{Generations, Member};
use super::singles::Singles;
use super::changes::Changes;
use super::image_manager::ImageManager;
use super::oci_store::OciStore;
use diverge_sdk::wire::server::received::Received;
use diverge_sdk::wire::server::session::Session;
use diverge_sdk::shared::Identity;
use diverge_sdk::wire::decode::Decode;
use crate::protocol::endpoints;
use diverge_sdk::provider::endpoints::ClientRequest;
use diverge_sdk::shared::error::Error;

/// Serve a connection: every scope its client opens, for as long as it
/// stays.
///
/// The provider's whole loop, one call per connection. The
/// [`Session`] yields each request beside the scope that answers it;
/// this reads the request to learn which endpoint it is, and spawns
/// that endpoint's handler with the decoded request and whatever it
/// needs from the arguments here. It returns when the connection has
/// ended AND everything it started has wound down.
///
/// # What the arguments are
///
/// `client_identity` is the other end's [`Identity`], as the
/// connection's handshake verified it — made before the session, in
/// the host's accept or dial — and every handler receives it. `address`
/// is the peer the socket came from: what the provider's log names
/// the connection by. It is a
/// signal rather than an identity.
///
/// The rest are what the provider supplies, shared because scopes run
/// concurrently and the traits — returning `impl Future` — cannot be
/// boxed behind one pointer — the [`CapacityReporter`] among them,
/// which `capacity` asks for the caller's room; the [`Capabilities`]
/// it holds out, which `info` answers and every handler that serves
/// an optional part of the protocol enforces — the Store, the registries, the
/// containers; the [`Directory`], one per provider,
/// through which a transfer on this connection finds a run
/// on any other of the same caller's; the [`Changes`], through which a listing on this
/// connection hears of a change made on any other; and the [`Exposures`], one per
/// provider that exposes and `None` on one that does not, which an
/// `expose::run` on this connection enters, an `expose::url` reads the
/// caller's base URL from, and the provider's own listener finds every
/// exposure in; and the [`Generations`], one per provider, with the
/// [`Member`] that is this connection's place in them — joined by
/// whoever calls this, before, and left by it after.
///
/// # A generation is stated where it is read
///
/// A [`generation`](diverge_sdk::provider::endpoints::generation)
/// request is judged in the arm that reads it, and only its answer is
/// a task: so every connection a greater generation ends is told
/// before this connection's next request is read, whether or not the
/// client waited for the answer. Being told is not being ended: a
/// connection ends when whoever serves it stops — see
/// [`Member::ended`] — and this serves its own until then.
///
/// # One open at a time
///
/// One scope is held at most once per connection — see
/// [the endpoints](diverge_sdk::provider::endpoints#one-open-at-a-time)
/// — and this is where they are claimed: the connection's own
/// [`Singles`], made here and never shared, claimed in the arm that
/// reads the request and before the handler is spawned. A claim that
/// fails is the endpoint's `AlreadyOpen` and the finish, and the
/// handler is never spawned. The handler holds the claim with its
/// scope, and lets it go before its finish.
///
/// # The handshake is done before
///
/// The connection reaching here is past its
/// [`handshake`](diverge_sdk::wire::handshake): each end's token, the
/// connector's first, verified. A token arriving after it is
/// [`HandleError::InvalidAuthorize`]: serving stops, the teardown below
/// runs exactly as it would for the connection ending, and the error
/// says why it ran early.
pub async fn handle<D, M, O, C>(
    mut session: Session,
    client_identity: Arc<Identity>,
    address: IpAddr,
    deployer: Arc<D>,
    image_manager: Arc<M>,
    oci_store: Arc<O>,
    capacity: Arc<C>,
    directory: Arc<Directory>,
    image_changes: Arc<Changes>,
    exposures: Option<Arc<Exposures>>,
    generations: Arc<Generations>,
    member: Member,
    capabilities: Arc<Capabilities>,
    log: Arc<Log>,
) -> Result<(), HandleError>
where
    D: ContainerDeployer + 'static,
    D::Error: Into<Error>,
    M: ImageManager + 'static,
    M::Error: Into<Error>,
    O: OciStore + 'static,
    O::Error: Into<Error>,
    C: CapacityReporter + 'static,
{
    // Owned here, so the drain at the bottom is over everything this
    // started and nothing else.
    let mut scopes = tokio::task::JoinSet::new();
    // How the loop ended: the connection going is [`Ok`], a token
    // arriving after the handshake is not — and both endings run the
    // same teardown below, which is why this is a variable rather than
    // two exits.
    let mut outcome = Ok(());
    // This connection's slot, and only its: see "One open at a
    // time" above.
    let singles = Singles::default();

    while let Some(received) = session.next().await {
        // Finished ones, so the set does not grow for the life of the
        // connection.
        while scopes.try_join_next().is_some() {}

        let (payload, scope) = match received {
            Received::Request(payload, scope) => (payload, scope),
            // Each end sends ONE token, in the handshake that was done
            // before this loop. Another is a peer disagreeing with this
            // one about what the handshake is, and nothing after that
            // disagreement is worth serving.
            Received::Auth(_) => {
                outcome = Err(HandleError::InvalidAuthorize);
                break;
            }
        };

        // The request's tag, and nothing of its body: see `Log`.
        match payload.first() {
            // A capacity, which every civilization asks every ten seconds:
            // written, it would be most of the log, and say nothing.
            Some(23) => {}
            Some(tag) => log.say(format!("{address} {} {} opened a request, tag {tag}", client_identity.issuer, client_identity.subject)),
            None => log.say(format!("{address} {} {} opened a request with no tag", client_identity.issuer, client_identity.subject)),
        }

        // The decode borrows `payload` and nothing borrows `scope`, so
        // every arm is free to move the scope into its task with the
        // decoded request in hand.
        match ClientRequest::decode(&payload)
            .unwrap_or_else(|error| match error {})
        {
            ClientRequest::ContainersAgentsRun(frame) => {
                let identity = Arc::clone(&client_identity);
                let deployer = Arc::clone(&deployer);
                let directory = Arc::clone(&directory);
                let capabilities = Arc::clone(&capabilities);
                scopes.spawn(async move {
                    endpoints::containers::agents::handle(
                        scope, frame, &identity, &*deployer, &capabilities, directory,
                    )
                    .await;
                });
            }
            ClientRequest::ContainersToolsRun(frame) => {
                let identity = Arc::clone(&client_identity);
                let deployer = Arc::clone(&deployer);
                let directory = Arc::clone(&directory);
                let capabilities = Arc::clone(&capabilities);
                scopes.spawn(async move {
                    endpoints::containers::tools::handle(
                        scope, frame, &identity, &*deployer, &capabilities, directory,
                    )
                    .await;
                });
            }
            ClientRequest::ImagesList(_) => {
                let scope = match singles.images_list.claim(scope) {
                    Ok(single) => single,
                    Err(scope) => {
                        scopes.spawn(endpoints::images::list::refuse(scope));
                        continue;
                    }
                };
                let identity = Arc::clone(&client_identity);
                let manager = Arc::clone(&image_manager);
                let changes = Arc::clone(&image_changes);
                let capabilities = Arc::clone(&capabilities);
                scopes.spawn(async move {
                    endpoints::images::list::handle(scope, &identity, &*manager, changes, &capabilities).await;
                });
            }
            ClientRequest::ImagesPush(frame) => {
                let identity = Arc::clone(&client_identity);
                let manager = Arc::clone(&image_manager);
                let changes = Arc::clone(&image_changes);
                let capabilities = Arc::clone(&capabilities);
                scopes.spawn(async move {
                    endpoints::images::push::handle(scope, frame, &identity, &*manager, changes, &capabilities).await;
                });
            }
            ClientRequest::ImagesMerge(frame) => {
                let identity = Arc::clone(&client_identity);
                let manager = Arc::clone(&image_manager);
                let changes = Arc::clone(&image_changes);
                let capabilities = Arc::clone(&capabilities);
                scopes.spawn(async move {
                    endpoints::images::merge::handle(scope, frame, &identity, &*manager, changes, &capabilities).await;
                });
            }
            ClientRequest::ImagesPublish(frame) => {
                let identity = Arc::clone(&client_identity);
                let manager = Arc::clone(&image_manager);
                let changes = Arc::clone(&image_changes);
                let capabilities = Arc::clone(&capabilities);
                scopes.spawn(async move {
                    endpoints::images::publish::handle(scope, frame, &identity, &*manager, changes, &capabilities).await;
                });
            }
            ClientRequest::ImagesDelete(frame) => {
                let identity = Arc::clone(&client_identity);
                let manager = Arc::clone(&image_manager);
                let changes = Arc::clone(&image_changes);
                let capabilities = Arc::clone(&capabilities);
                scopes.spawn(async move {
                    endpoints::images::delete::handle(scope, frame, &identity, &*manager, changes, &capabilities).await;
                });
            }
            ClientRequest::ImagesRead(frame) => {
                let identity = Arc::clone(&client_identity);
                let store = Arc::clone(&oci_store);
                let deployer = Arc::clone(&deployer);
                let capabilities = Arc::clone(&capabilities);
                scopes.spawn(async move {
                    endpoints::images::read::handle(scope, frame, &identity, &*store, deployer, &capabilities).await;
                });
            }
            ClientRequest::Info(_) => {
                let capabilities = Arc::clone(&capabilities);
                scopes.spawn(async move {
                    endpoints::info::handle(scope, &capabilities).await;
                });
            }
            ClientRequest::Capacity(_) => {
                let identity = Arc::clone(&client_identity);
                let reporter = Arc::clone(&capacity);
                scopes.spawn(async move {
                    endpoints::capacity::handle(scope, &identity, &*reporter).await;
                });
            }
            ClientRequest::Generation(frame) => {
                // Judged here, and not in the task: see "A generation
                // is stated where it is read" above.
                let stated = generations.state(&member, frame.generation).await;
                let member = member.clone();
                scopes.spawn(async move {
                    endpoints::generation::handle(scope, stated, member).await;
                });
            }
            ClientRequest::ExposeUrl(_) => {
                let identity = Arc::clone(&client_identity);
                let exposures = exposures.clone();
                scopes.spawn(async move {
                    endpoints::expose::url::handle(scope, &identity, exposures).await;
                });
            }
            ClientRequest::ExposeRun(frame) => {
                let identity = Arc::clone(&client_identity);
                let exposures = exposures.clone();
                scopes.spawn(async move {
                    endpoints::expose::run::handle(scope, frame, &identity, exposures).await;
                });
            }
            ClientRequest::Invalid(_) => scope.send_response_finish().await,
        }
    }

    // The connection is gone — or serving stopped early, over a
    // token that had no business arriving. Either way, dropping
    // the session is what tells every scope still being served: their
    // feeds close, and the handlers wind down on their own, containers
    // stopped and registries cleaned. The drain is never an abort, and
    // an early ending does not change that: the scopes in flight were
    // authorized, and the work they did was real.
    drop(session);
    while scopes.join_next().await.is_some() {}
    outcome
}

/// A connection that stopped being served early.
///
/// What [`handle`] returns instead of `()`. Once a connection is past
/// its handshake, nothing that happens on it is an error HERE but a
/// token arriving again, because every other failure belongs to some
/// scope and travels inside it. None of this reaches the peer: it is
/// for the provider, which drops the connection when this returns and
/// may want its log to say why.
#[derive(Debug)]
pub enum HandleError {
    /// A token arrived after the handshake.
    ///
    /// Each end sends one, before everything else. A peer that presents
    /// another is disagreeing about what the handshake is, and serving
    /// stopped where the disagreement started.
    InvalidAuthorize,
}

impl fmt::Display for HandleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HandleError::InvalidAuthorize => f.write_str("a token arrived after the handshake"),
        }
    }
}

impl std::error::Error for HandleError {}
