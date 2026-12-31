//! An authorizer held to what one is, before it is named.

use std::sync::Arc;

use diverge_sdk::civilization::authorizer::Authorizer;
use diverge_sdk::shared::containers::info::Scope;

use crate::civilization::Civilization;
use crate::containers::{deploy, images};
use crate::store::{self, agents, tools, tools_templates};
use diverge_sdk::civilization::reference;

/// Why an authorizer may not be named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// Its template, or its tool, is not there: `AuthorizerNotFound`.
    NotFound,
    /// Anything else, in a sentence: `Error`.
    Error(String),
}

/// Whether `authorizer` is one that may be named, asked before the
/// transaction that [names](super::name) it begins, since an image's
/// document may have to be read from whoever holds the image. The rules,
/// in order:
///
/// 1. **Admin and none may always be named.**
/// 2. **Its template is there**, on record. A tool one agent owns is
///    there too. Else [`NotFound`](Refused::NotFound).
/// 3. **Its image is a tool's, of the scope named**: `instance` where an
///    agent is named, `template` where none is.
/// 4. **Its image's document says `authorizer`.**
///
/// Nothing else is asked of it here. Whether a tool that is not there may
/// be made is asked as it is made, and whether one can be started, as it
/// is started.
pub async fn fit(civilization: &Arc<Civilization>, authorizer: &Authorizer) -> Result<Result<(), Refused>, store::Error> {
    // Rule 1.
    let (id, owner) = match authorizer {
        Authorizer::Admin(_) | Authorizer::None(_) => return Ok(Ok(())),
        Authorizer::Instance(named) => (&named.template, Some(&named.agent)),
        Authorizer::Template(named) => (&named.template, None),
    };
    // Rule 2.
    let template = {
        let mut conn = civilization.store.acquire().await?;
        let Some(record) = tools_templates::by_id(&mut conn, id, false).await? else {
            return Ok(Err(Refused::NotFound));
        };
        if let Some(agent) = owner {
            let reference = reference::Agent::TemplateIndex { template: agent.template.clone(), index: agent.index };
            let Some(agent) = agents::by_reference(&mut conn, &reference, false).await? else {
                return Ok(Err(Refused::NotFound));
            };
            if tools::by_scope(&mut conn, id, Scope::Instance, Some(agent.id), false).await?.is_none() {
                return Ok(Err(Refused::NotFound));
            }
        }
        record.template
    };
    let refused = |why: String| Ok(Err(Refused::Error(format!("the authorizer: {why}"))));
    // Rule 3.
    let document = match images::document(civilization, &template.image).await? {
        Ok(document) => document,
        Err(why) => return refused(why),
    };
    let document = match deploy::of_tool(document) {
        Ok(document) => document,
        Err(why) => return refused(why),
    };
    match (document.scope, owner) {
        (Scope::Instance, Some(_)) | (Scope::Template, None) => {}
        (Scope::Instance, None) => return refused("the image's tool is one for each agent, so the agent that owns it is to be named".to_string()),
        (Scope::Template, Some(_)) => return refused("the image's tool is no agent's in particular, so no agent is to be named".to_string()),
    }
    // Rule 4.
    if !document.authorizer {
        return refused("the image's document does not say `authorizer`".to_string());
    }
    Ok(Ok(()))
}
