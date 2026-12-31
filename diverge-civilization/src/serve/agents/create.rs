//! Creating an agent.

use diverge_sdk::civilization::lifecycle::Cause;
use diverge_sdk::civilization::endpoints::agents::create::client::request;
use diverge_sdk::civilization::endpoints::agents::create::server::response::{Created, Frame};
use std::sync::Arc;

use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::containers::{self, deploy, eager, images};
use crate::civilization::{Civilization, Kind};
use crate::judge::Who;
use crate::serve::reply;
use crate::store::{self, agents, agents_templates, tools, tools_templates};
use futures_util::future;

/// Answer the create and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// The error for a template that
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
/// 1. The template is read first, on a connection given back at once;
///    one that is not there is answered then, and nothing is asked.
/// 2. The image's document is found as [`images::document`] finds it —
///    the record, else whoever holds the image, the document then
///    left on record. An image with none is the `image` error.
/// 3. A document that is a tool's is the `image` error too: an agent
///    is made of an agent's image. An agent's document says at least
///    one of `chat` and `structured_decisions`, by its own rules.
/// 4. The document of every tool template the template lists is found the
///    same way, all at once. One that has none, or an agent's, is the
///    error.
/// 5. Then the create, as stated above, its checks made again in its
///    own transaction, and in the same one **the tools of its template**:
///    each found or made, `who` its maker, as every tool is — see
///    [`made`](deploy::made) — and the agent's from then on, in the order
///    the template lists them. One that may not be made is the error,
///    and nothing is made, the agent neither. The lock of every tool
///    template is taken before anything is written, and the template's
///    row after them, so neither is deleted under this.
/// 6. Committed, what those tools expose is opened, and each eager one is
///    kept from now. One that is not opened, or does not start, is not
///    this create's to refuse: it fails the agent's start. A civilization
///    that stops here does both as it starts.
///
/// Every error of a tool names its template by id.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    // Rule 1.
    let (image, listed) = {
        let mut conn = civilization.store.acquire().await?;
        let Some(template) = agents_templates::by_id(&mut conn, &frame.inner.template, false).await? else {
            return Ok(Frame::Error(reply::failure(&"the agent template named is none the civilization has")));
        };
        let mut listed = Vec::with_capacity(template.template.tools.len());
        for id in &template.template.tools {
            let Some(record) = tools_templates::by_id(&mut conn, id, false).await? else {
                return Ok(unmade(id, "it is not there"));
            };
            listed.push(record);
        }
        (containers::image(&template.template.image), listed)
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
    // Rule 4.
    let read = future::join_all(listed.iter().map(|record| images::document(civilization, &record.template.image))).await;
    let mut documents = Vec::with_capacity(listed.len());
    for (record, read) in listed.iter().zip(read) {
        match read?.and_then(deploy::of_tool) {
            Ok(document) => documents.push(document),
            Err(why) => return Ok(unmade(&record.id, &why)),
        }
    }
    // Rule 5.
    let mut tx = civilization.store.begin().await?;
    let Some(creator) = who.creator(&mut tx).await? else {
        return Ok(Frame::Unauthorized);
    };
    let inner = frame.inner;
    let locked: Vec<String> = listed.iter().map(|record| record.id.clone()).collect();
    tools::lock_all(&mut tx, &locked).await?;
    let Some(template) = agents_templates::by_id(&mut tx, &inner.template, true).await? else {
        return Ok(Frame::Error(reply::failure(&"the agent template named is none the civilization has")));
    };
    // What the image needs and what the template adds is a limit.
    if let Err(why) = images::limits(&document, template.template.extra_memory, template.template.extra_disk) {
        return Ok(Frame::Error(reply::image(&why)));
    }
    let new = agents::New {
        template: inner.template,
        name: frame.name,
        creator,
    };
    let (id, index) = match agents::create(&mut tx, &new).await? {
        agents::Created::Created(id, index) => (id, index),
        agents::Created::Exists => return Ok(Frame::InUse),
    };
    let mut made = Vec::with_capacity(listed.len());
    for (record, document) in listed.iter().zip(&documents) {
        match deploy::made(&mut tx, &record.id, &record.template, document, Some(id), &new.creator).await? {
            Ok((tool, _)) => {
                tools::holds::add(&mut tx, tool.id, id).await?;
                made.push(tool);
            }
            Err(why) => return Ok(unmade(&record.id, &why)),
        }
    }
    tx.commit().await?;
    civilization.live.changed(Kind::Agents);
    // Rule 6.
    if !made.is_empty() {
        let keys: Vec<_> = made.iter().map(|tool| tool.id).collect();
        crate::exposures::sync(civilization, Some(&keys)).await;
        for tool in made.iter().filter(|tool| tool.is_eager()) {
            eager::held(civilization, tool.id, Cause::Attachment).await;
        }
        civilization.live.changed(Kind::Tools);
    }
    // An eager agent is kept from its making: its supervisor starts it.
    eager::keep_agent(civilization, id, Cause::Create).await;
    Ok(Frame::Created(Created { name: new.name, template: new.template, index }))
}

/// The error for a tool of the agent's template that may not be made.
fn unmade(tool_template: &str, why: &str) -> Frame {
    Frame::Error(reply::failure(&format!("the tool template {tool_template}, which the agent template lists: {why}")))
}
