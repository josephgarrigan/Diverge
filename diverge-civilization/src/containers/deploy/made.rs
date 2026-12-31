//! A tool found, or made.

use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::endpoints::tools::templates::Template;
use diverge_sdk::civilization::expose;
use diverge_sdk::shared::containers::info;
use sqlx::PgConnection;

use crate::store::tools::{self, Tool};
use crate::store::{self, AgentId};

/// The tool of the template under its owner — `agent`, or nobody, as
/// the scope of `document`, its image's, says — found or made now, and
/// whether it was made; else why it may not be made, in a sentence.
/// Whatever comes to use a tool comes by it here: an agent's create, an
/// attach, an authorizer named. The rules:
///
/// 1. **Under the template's lock**, which is the caller's to hold: see
///    [`lock`](tools::lock).
/// 2. **One that is there is the answer**, and is held to nothing: it
///    was when it was made, and a template never changes.
/// 3. **One that is not is made only if it may be**: its template keeps
///    [`holds`], and no other tool has a path of its: see
///    [`conflicts`](crate::exposures::conflicts). A refusal leaves the
///    transaction to be dropped.
pub async fn made(
    conn: &mut PgConnection,
    template_id: &str,
    template: &Template,
    document: &info::Tool,
    agent: Option<AgentId>,
    creator: &Creator,
) -> Result<Result<(Tool, bool), String>, store::Error> {
    let owner = match document.scope {
        info::Scope::Instance => agent,
        info::Scope::Template => None,
    };
    // Rule 2.
    if let Some(found) = tools::by_scope(conn, template_id, document.scope, owner, false).await? {
        return Ok(Ok((found, false)));
    }
    // Rule 3.
    if let Err(why) = holds(template, document) {
        return Ok(Err(why));
    }
    let tool = tools::create(conn, &tools::New { template: template_id, scope: document.scope, owner_agent: owner, creator }).await?;
    if let Some(why) = crate::exposures::conflicts(conn, tool.id).await? {
        return Ok(Err(why));
    }
    Ok(Ok((tool, true)))
}

/// The document as a tool's, or, of an agent's image, why no tool is
/// made from it.
pub fn of_tool(document: info::Document) -> Result<info::Tool, String> {
    match document {
        info::Document::Tool(document) => Ok(document),
        info::Document::Agent(_) => Err("the image's document is an agent's, and a tool is made from a tool's image".to_string()),
    }
}

/// Whether a tool may be made from the template, by its image's
/// document. The rules, in order:
///
/// 1. **What the image needs and what the template adds is a
///    limit**: neither sum is past what one can say.
/// 2. **A tool that is one for each agent names no path.** Where the
///    image's scope is `instance`, no exposure of the template names a
///    `path`: rule 3 of [`expose`](diverge_sdk::civilization::expose). It
///    may name a provider.
/// 3. **What is exposed is there.** Every exposure of the template is
///    of a door the image's document states, its `frontend` or its
///    `api`: rule 10 of [`expose`](diverge_sdk::civilization::expose).
///
/// The reason it may not, in a sentence.
fn holds(template: &Template, document: &info::Tool) -> Result<(), String> {
    // Rule 1.
    document.memory.checked_add(template.extra_memory).ok_or("the image's memory and the template's extra_memory are together more than a limit can be")?;
    document.disk.checked_add(template.extra_disk).ok_or("the image's disk and the template's extra_disk are together more than a limit can be")?;
    // Rule 2.
    if document.scope == info::Scope::Instance && template.expose.iter().any(|entry| entry.path.is_some()) {
        return Err("the image's tool is one for each agent, so its template can name no path for what it exposes".to_string());
    }
    // Rule 3.
    for entry in &template.expose {
        let (there, called) = match entry.door {
            expose::Door::Frontend => (document.frontend, "frontend"),
            expose::Door::Api => (document.api, "API"),
        };
        if !there {
            return Err(format!("the template exposes the tool's {called}, and the image has none"));
        }
    }
    Ok(())
}
