//! One HTTP request through one of a tool's two doors: its
//! frontend, or its API.

use std::sync::Arc;

use diverge_sdk::civilization::reference;
use diverge_sdk::shared::containers::frontend::request::Head;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::resolve::resolve;
use crate::containers::{Door, StartError};
use crate::civilization::Civilization;
use crate::judge::Who;
use crate::serve::{files, reply};
use crate::store;

/// Send the request through `door`, serve its answer and its body,
/// and finish the scope: a [`frontend`](super::frontend) request and
/// an [`api`](super::api) request alike, each answered in its own
/// frame `A`.
pub async fn handle<A: files::Answer>(scope: ScopeHandle, tool: reference::Tool, head: Head, who: Who, civilization: &Arc<Civilization>, door: Door) {
    if let Err(error) = serve::<A>(&scope, tool, head, who, civilization, door).await {
        reply::reply(&scope, &A::error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// The rules, in the order they are answered:
///
/// 1. `NotFound` for a tool that is none.
/// 2. An `Error` for a requester that cannot be attested as a caller
///    (see [`files::caller`]).
/// 3. The door's `NoFrontend` or `NoApi` for a tool whose image
///    declares none, before anything is started.
/// 4. The tool's container deployed if it was down (see
///    [`files::open_tool`]), which failing is the `Error`, and
///    `NotFound` for a tool gone since.
/// 5. The request (see [`files::door`]), the run held up while it is
///    answered.
async fn serve<A: files::Answer>(scope: &ScopeHandle, tool: reference::Tool, head: Head, who: Who, civilization: &Arc<Civilization>, door: Door) -> Result<(), store::Error> {
    let mut conn = civilization.store.acquire().await?;
    // Rule 1.
    let Some((tool, _)) = resolve(&mut conn, civilization, &tool, false).await? else {
        reply::reply(scope, &A::not_found()).await;
        return Ok(());
    };
    // Rule 2.
    let identity = who.identity(&mut conn).await?;
    drop(conn);
    let caller = match files::caller(civilization, &who, identity).await {
        Ok(caller) => caller,
        Err(error) => {
            reply::reply(scope, &A::error(reply::failure(&error))).await;
            return Ok(());
        }
    };
    // Rule 3.
    match files::declares(civilization, &tool.declared.image, door).await? {
        Ok(true) => {}
        Ok(false) => {
            reply::reply(scope, &A::undeclared()).await;
            return Ok(());
        }
        Err(error) => {
            reply::reply(scope, &A::error(reply::failure(&error))).await;
            return Ok(());
        }
    }
    // Rule 4.
    let opened = match files::open_tool(civilization, tool.id, door.cause()).await {
        Ok(opened) => opened,
        Err(StartError::Gone) => {
            reply::reply(scope, &A::not_found()).await;
            return Ok(());
        }
        Err(error) => {
            reply::reply(scope, &A::error(reply::failure(&error))).await;
            return Ok(());
        }
    };
    opened.touch();
    // Rule 5.
    if let Err(error) = files::door::<A>(scope, &opened, head, &caller, door).await {
        reply::reply(scope, &A::error(reply::failure(&error))).await;
    }
    Ok(())
}
