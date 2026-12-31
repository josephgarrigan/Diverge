//! One request, put to its caller's authorizer.

use std::sync::Arc;

use diverge_sdk::civilization::authorizer::Authorizer;
use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::lifecycle::Cause;
use diverge_sdk::shared::containers::authorizer::request::Request;
use diverge_sdk::shared::containers::authorizer::response::Answer;
use diverge_sdk::shared::error::Error;
use sqlx::PgConnection;

use crate::civilization::Civilization;
use crate::containers::Arrival;
use crate::judge::{Container, Who};
use crate::serve::{files, reply};
use crate::store::tools::named::{self, Namer};
use crate::store::{self, ToolId, accounts, agents, agents_templates, tools};

/// What came of asking.
#[derive(Debug, Clone, PartialEq)]
pub enum Decision {
    /// The request is served.
    Authorized,
    /// The authorizer said no, and what it said with it, if anything.
    Unauthorized(Option<String>),
    /// The authorizer gave no answer, and why.
    Failed(Error),
    /// The caller left before the authorizer answered.
    Left,
}

/// A request put to its caller's authorizer: which, and what came of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Asked {
    /// The authorizer that was asked: `Admin` where the caller is an
    /// administrator, whatever its account names. `None` where the
    /// caller is on record no more, or its record could not be read,
    /// and nothing was asked.
    pub authorizer: Option<Authorizer>,
    /// What came of it.
    pub decision: Decision,
}

/// Who asks, and what answers for it, as of now.
struct Caller {
    creator: Creator,
    authorizer: Authorizer,
    /// The tool the authorizer is; `None` for `Admin` and `None`, and for one
    /// whose tool is not on record.
    tool: Option<ToolId>,
}

/// Whether the request at `path`, of the bytes `payload` — its tag, then
/// its body — may be served for `who`. The rules:
///
/// 1. **Read fresh.** The caller's authorizer is read now: an
///    administrator's is `Admin`, whatever its account names; another
///    account's is its account's; a container's is its template's. A
///    caller on record no more is `Unauthorized`.
/// 2. **Admin authorizes, and none refuses**, and nothing is asked.
/// 3. **A tool is asked**: started where it is down, held up while it is
///    asked, and told who asks, the path and the whole body. What it says
///    with a refusal goes with it; what it says with a yes is dropped. Whatever
///    keeps it from answering is `Failed`, with why.
/// 4. **Nothing is held meanwhile.** The connection to the database is
///    given back before the tool is started or asked.
/// 5. **Nothing is timed.** It waits for as long as the tool takes, or
///    until `gone`, which resolves once whoever asks has left: the tool
///    is waited for no longer, and what came of it is `Left`. An answer
///    that is there by then stands.
/// 6. **A message holds its own sender's alone meanwhile**: `arrival`, its
///    place in its agent's order, is told that a tool is asked: rule 9 of
///    [`Arrivals`](crate::containers::Arrivals).
pub async fn authorize(path: &str, payload: &[u8], who: &Who, arrival: Option<&mut Arrival>, gone: impl Future<Output = ()>, civilization: &Arc<Civilization>) -> Asked {
    // Rules 1 and 4.
    let caller = {
        let read = async {
            let mut conn = civilization.store.acquire().await?;
            caller(&mut conn, who).await
        };
        match read.await {
            Ok(Some(caller)) => caller,
            Ok(None) => return Asked { authorizer: None, decision: Decision::Unauthorized(None) },
            Err(error) => return Asked { authorizer: None, decision: Decision::Failed(reply::failure(&error)) },
        }
    };
    // Rule 2.
    let settled = match &caller.authorizer {
        Authorizer::Admin(_) => Some(Decision::Authorized),
        Authorizer::None(_) => Some(Decision::Unauthorized(None)),
        Authorizer::Instance(_) | Authorizer::Template(_) => None,
    };
    if let Some(decision) = settled {
        return Asked { authorizer: Some(caller.authorizer), decision };
    }
    // Rule 6.
    if let Some(arrival) = arrival {
        arrival.asked().await;
    }
    // Rules 3 and 5.
    let body = payload.get(1..).unwrap_or_default();
    let decision = tokio::select! {
        biased;
        answer = ask(caller.tool, caller.creator, path, body, civilization) => match answer {
            Ok(Answer { authorized: true, .. }) => Decision::Authorized,
            Ok(Answer { authorized: false, message }) => Decision::Unauthorized(message),
            Err(why) => Decision::Failed(reply::failure(&why)),
        },
        () = gone => Decision::Left,
    };
    Asked { authorizer: Some(caller.authorizer), decision }
}

/// Rule 3 of [`authorize`].
async fn ask(tool: Option<ToolId>, caller: Creator, path: &str, body: &[u8], civilization: &Arc<Civilization>) -> Result<Answer, String> {
    let request = Request {
        caller,
        path: path.to_string(),
        request: serde_json::from_slice(body).map_err(|error| format!("the request's body is not JSON: {error}"))?,
    };
    let tool = tool.ok_or("the authorizer is not there")?;
    let opened = files::open_tool(civilization, tool, Cause::Authorizer).await.map_err(|error| format!("the authorizer could not be started: {error}"))?;
    opened.touch();
    let answer = opened.authorize(request).await.map_err(|error| format!("the authorizer gave no answer: {error}"))?;
    opened.touch();
    Ok(answer)
}

/// Rule 1 of [`authorize`].
async fn caller(conn: &mut PgConnection, who: &Who) -> Result<Option<Caller>, store::Error> {
    let Some(creator) = who.creator(conn).await? else {
        return Ok(None);
    };
    let (authorizer, tool) = match who {
        Who::Account(id) => {
            let Some(account) = accounts::by_id(conn, *id).await? else {
                return Ok(None);
            };
            if account.admin {
                (Authorizer::ADMIN, None)
            } else {
                (account.authorizer, named::by(conn, Namer::Account(*id)).await?)
            }
        }
        Who::Container(running) => match running.container {
            Container::Agent(id) => {
                let Some(agent) = agents::by_id(conn, id, false).await? else {
                    return Ok(None);
                };
                let Some(record) = agents_templates::by_id(conn, &agent.template, false).await? else {
                    return Ok(None);
                };
                (record.template.authorizer, named::by(conn, Namer::AgentTemplate(&agent.template)).await?)
            }
            Container::Tool(id) => {
                let Some(tool) = tools::by_id(conn, id, false).await? else {
                    return Ok(None);
                };
                (tool.declared.authorizer, named::by(conn, Namer::ToolTemplate(&tool.template)).await?)
            }
        },
    };
    Ok(Some(Caller { creator, authorizer, tool }))
}
