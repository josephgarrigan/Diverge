//! One run, from its request to its finish.

use diverge_sdk::shared::Identity;
use std::sync::Arc;

use serde_json::Value;

use super::begin::Begun;
use super::family::Runs;
use super::run::{Run, send};
use super::{relay, serve, setup};
use crate::protocol::container_deployer::ContainerDeployer;
use crate::protocol::directory::Directory;
use crate::protocol::release::Release;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use diverge_sdk::shared::containers::request::Container;
use diverge_sdk::provider::endpoints::info::server::response::Capabilities;
use diverge_sdk::shared::containers::response::Id;
use diverge_sdk::shared::error::Error;

/// Run the container the request describes for as long as the scope
/// lives, and end the scope.
///
/// In order:
///
/// 0. A provider that runs no containers — its `containers`
///    capability `false`, see [`Capabilities`] — refuses the run
///    with the family's `Unsupported`, and the scope finishes on it:
///    before anything is fetched or deployed.
/// 1. The container is brought up — see
///    [`setup::prepare`](super::setup::prepare): the
///    deploy, the proxy dialled, the family's begin, the id minted
///    and the container entered in the directory — with its proxy
///    connection, for transfers — then the container
///    registered with the caller, the id told. A failed nonce check is the
///    family's `ProofFailed`, any other failure the run's error, and
///    the scope finishes on it.
/// 2. The id is sent, with the source the image was taken from. From here the container is running for the
///    caller.
/// 3. The relays are spawned: the proxy's asks on the begin scope,
///    and — on an agent container — the agent's
///    chunks onto the main stream, the loop's `Active` and
///    `Inactive` among them; on a tool container, its `Active` and
///    `Inactive` onto the main stream, the begin's end heard with
///    them.
/// 4. The caller's channels are served until the run ends: a cancel,
///    the container leaving, or the caller going away.
/// 5. The teardown, the same for every ending: the directory entry
///    removed, the container stopped and its proxy's router ended,
///    every task ended, and the finish. Every step of it is a release that also runs at the
///    drop — see [`Release`](crate::protocol::release::Release) — so a run that panics or is cancelled before here still
///    gives everything back.
pub(crate) async fn run<R, D>(
    scope: ScopeHandle,
    client_identity: &Identity,
    request: &Container,
    arguments: Value,
    deployer: &D,
    capabilities: &Capabilities,
    directory: Arc<Directory>,
) where
    R: Runs,
    D: ContainerDeployer,
    D::Error: Into<Error>,
{
    let scope = Arc::new(scope);

    let Some(held_out) = capabilities.containers.as_ref() else {
        send(&scope, R::unsupported()).await;
        scope.send_response_finish().await;
        return;
    };

    let identity: Arc<Identity> = Arc::new(client_identity.clone());
    let prepared = match setup::prepare::<R, D>(&scope, &identity, request, arguments, deployer, &directory, held_out).await
    {
        Ok(prepared) => prepared,
        Err(failed) => {
            match failed {
                setup::Failed::ProofFailed => send(&scope, R::proof_failed()).await,
                setup::Failed::Error(error) => send(&scope, R::error(&error)).await,
            }
            scope.send_response_finish().await;
            return;
        }
    };

    let id = prepared.id.clone();
    send(&scope, R::id(&Id { id: id.clone(), source: prepared.source.clone() }, prepared.begun.name.as_deref())).await;

    // The container was registered with the caller in the setup; what
    // it declared is not needed again.
    let Begun {
        begin,
        asks,
        chunks,
        activity,
        dependencies: _,
        permissions: _,
        name: _,
    } = prepared.begun;
    let run = Arc::new(Run::new(
        Arc::clone(&scope),
        identity,
        Arc::clone(&directory),
        prepared.proxy,
        begin,
        prepared.meter,
    ));
    // Every task of the run holds the run, so a run that never reaches
    // its teardown would be held by its own tasks for good: the
    // shutdown is a release too.
    let shutdown = Release::new({
        let run = Arc::clone(&run);
        async move { run.shutdown().await }
    });
    run.spawn(relay::relay::<R>(Arc::clone(&run), asks)).await;
    if let Some(chunks) = chunks {
        run.spawn(relay::chunks(Arc::clone(&run), chunks)).await;
    }
    if let Some(activity) = activity {
        run.spawn(relay::activity(Arc::clone(&run), activity)).await;
    }
    let _end = serve::serve::<R>(&run).await;

    prepared.removal.now().await;
    prepared.stop.now().await;
    shutdown.now().await;
    scope.send_response_finish().await;
}
