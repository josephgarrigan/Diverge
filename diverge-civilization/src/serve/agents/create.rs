//! Creating an agent.

use diverge_sdk::civilization::lifecycle::Cause;
use diverge_sdk::civilization::endpoints::agents::create::client::request;
use diverge_sdk::civilization::endpoints::agents::create::server::response::{Created, Frame};
use std::sync::Arc;

use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::containers::{self, images};
use crate::civilization::{Civilization, Kind};
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, agents, agents_templates};

/// Answer the create and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` without the `create` grant; the error for a template that
/// is not there; `InUse` for a name another agent has; else the agent
/// made, answered with its name, its template and its index, the index
/// the next for its template,
/// nothing running: the container is work made from the record on
/// its first use — but that an eager agent is kept from now on, its
/// container started at once, see
/// [`keep_agent`](crate::containers::eager::keep_agent). No account:
/// an agent holds none.
///
/// The template's image is held to its document before anything is
/// made, and before the transaction that makes it begins, so nothing
/// of the store is held while a provider or a civilization is waited for:
///
/// 1. The grant and the template are read first, on a connection
///    given back at once; a caller without the grant, or a template
///    that is not there, is answered then, and nothing is asked.
/// 2. The image's document is found as [`images::document`] finds it —
///    the record, else whoever holds the image, the document then
///    left on record. An image with none is the `image` error.
/// 3. A document that is a tool's is the `image` error too: an agent
///    is made of an agent's image. An agent's document says at least
///    one of `chat` and `structured_decisions`, by its own rules.
/// 4. Then the create, as stated above, its checks made again in its
///    own transaction.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    // Rule 1.
    let image = {
        let mut conn = civilization.store.acquire().await?;
        let Some(standing) = Standing::of(&mut conn, who.clone()).await? else {
            return Ok(Frame::Forbidden);
        };
        if !judge::agents::create(&standing) {
            return Ok(Frame::Forbidden);
        }
        let Some(template) = agents_templates::by_id(&mut conn, &frame.inner.template, false).await? else {
            return Ok(Frame::Error(reply::failure(&"the agent template named is none the civilization has")));
        };
        containers::image(&template.template.image)
    };
    // Rule 2 and 3.
    let document = match images::document(civilization, &image).await? {
        Err(why) => return Ok(Frame::Error(reply::image(&why))),
        Ok(document) => {
            if document.agent().is_none() {
                return Ok(Frame::Error(reply::image("the image's document is a tool's, and an agent is made of an agent's image")));
            }
            document
        }
    };
    let mut tx = civilization.store.begin().await?;
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::agents::create(&standing) {
        return Ok(Frame::Forbidden);
    }
    let inner = frame.inner;
    let Some(template) = agents_templates::by_id(&mut tx, &inner.template, false).await? else {
        return Ok(Frame::Error(reply::failure(&"the agent template named is none the civilization has")));
    };
    // What the image needs and what the template adds is a limit.
    if let Err(why) = images::limits(&document, template.template.extra_memory, template.template.extra_disk) {
        return Ok(Frame::Error(reply::image(&why)));
    }
    let new = agents::New {
        template: inner.template,
        name: frame.name,
        creator: standing.creator.clone(),
    };
    let (id, index) = match agents::create(&mut tx, &new).await? {
        agents::Created::Created(id, index) => (id, index),
        agents::Created::Exists => return Ok(Frame::InUse),
    };
    tx.commit().await?;
    civilization.live.changed(Kind::Agents);
    // An eager agent is kept from its making: its supervisor starts it.
    containers::eager::keep_agent(civilization, id, Cause::Create).await;
    Ok(Frame::Created(Created { name: new.name, template: new.template, index }))
}
