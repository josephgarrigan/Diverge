//! An authorizer named, in the transaction that names it.

use diverge_sdk::civilization::authorizer::Authorizer;
use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::reference;
use diverge_sdk::shared::containers::info::{self, Scope};
use sqlx::PgConnection;

use super::Refused;
use crate::containers::deploy;
use crate::store::tools::named::{self, Namer};
use crate::store::{self, ToolId, agents, image_info, tools, tools_templates};

/// `namer` names `authorizer` from here on, and nothing it named before:
/// the tools that came to be named, or to be named by it no more, which
/// [`settle`](super::settle) is given once the transaction has
/// committed. The authorizer [fits](super::fit) already. The rules:
///
/// 1. **Under the template's lock**, taken here and held to the
///    transaction's end, which what deletes a tool, and an agent that
///    owns one, takes too: the tool is found or made, and named, before
///    either can see it named by nobody.
/// 2. **There still.** A template or a tool deleted since it was found
///    to fit is [`NotFound`](Refused::NotFound).
/// 3. **Made where there is none**, for a tool that is no agent's in
///    particular, `creator` its maker, as every tool is made: see
///    [`made`](deploy::made). One that may not be made is not named, and
///    leaves the transaction to be dropped. One that is there is held to
///    nothing more: whether it can be started is asked where it is.
pub async fn name(conn: &mut PgConnection, namer: Namer<'_>, authorizer: &Authorizer, creator: &Creator) -> Result<Result<Vec<ToolId>, Refused>, store::Error> {
    let tool = match authorizer {
        Authorizer::Admin(_) | Authorizer::None(_) => None,
        Authorizer::Instance(named) => {
            // Rule 1.
            tools::lock(conn, &named.template).await?;
            // Rule 2.
            let reference = reference::Agent::TemplateIndex { template: named.agent.template.clone(), index: named.agent.index };
            let Some(agent) = agents::by_reference(conn, &reference, false).await? else {
                return Ok(Err(Refused::NotFound));
            };
            let Some(tool) = tools::by_scope(conn, &named.template, Scope::Instance, Some(agent.id), false).await? else {
                return Ok(Err(Refused::NotFound));
            };
            Some(tool.id)
        }
        Authorizer::Template(named) => {
            // Rule 1.
            tools::lock(conn, &named.template).await?;
            // Rule 2.
            let Some(record) = tools_templates::by_id(conn, &named.template, false).await? else {
                return Ok(Err(Refused::NotFound));
            };
            // Rule 3.
            let Some(info::Document::Tool(document)) = image_info::by_digest(conn, &record.template.image.digest).await? else {
                return Ok(Err(Refused::NotFound));
            };
            match deploy::made(conn, &named.template, &record.template, &document, None, creator).await? {
                Ok((tool, _)) => Some(tool.id),
                Err(why) => return Ok(Err(Refused::Error(format!("the authorizer: {why}")))),
            }
        }
    };
    Ok(Ok(named::set(conn, namer, tool).await?))
}
