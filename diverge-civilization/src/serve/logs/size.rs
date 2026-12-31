//! How much disk logs take up.

use diverge_sdk::civilization::endpoints::logs::Subject;
use diverge_sdk::civilization::endpoints::logs::size::client::request;
use diverge_sdk::civilization::endpoints::logs::size::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use sqlx::PgConnection;

use crate::civilization::Civilization;
use crate::logs::{self, Book};
use crate::serve::logs::Failure;
use crate::serve::reply;
use crate::store::{self, AccountId, AgentId, ToolId};

/// Answer the size and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// The size of the logs asked of. The rules:
///
/// 1. **Nobody named, every log**: see [`logs::size`].
/// 2. **Every one named is there, or no size is given**: `NotFound` names
///    each that is none.
/// 3. **Else the entries of those named**, one named twice counted once:
///    see [`logs::size_of`]. One deleted since it was found has none.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, Failure> {
    let mut conn = civilization.store.acquire().await?;
    // Rule 1.
    let Some(named) = frame.of else {
        return Ok(Frame::Bytes(logs::size(&mut conn).await?));
    };
    // Rule 2.
    let mut found = Vec::with_capacity(named.len());
    let mut none = Vec::new();
    for subject in named {
        match find(&mut conn, &subject).await? {
            Some(log) => found.push(log),
            None if none.contains(&subject) => {}
            None => none.push(subject),
        }
    }
    if !none.is_empty() {
        return Ok(Frame::NotFound { of: none });
    }
    // Rule 3.
    Ok(Frame::Bytes(logs::size_of(&mut conn, &found).await?))
}

/// The log `subject` names, by its owner and its owner's type; `None`
/// where it names none.
async fn find(conn: &mut PgConnection, subject: &Subject) -> Result<Option<(i64, &'static str)>, store::Error> {
    Ok(match subject {
        Subject::Agent(agent) => store::agents::by_reference(conn, agent, false).await?.map(|agent| (agent.id.owner(), AgentId::OWNER_TYPE)),
        Subject::Tool(tool) => store::tools::by_reference(conn, tool, false).await?.map(|tool| (tool.id.owner(), ToolId::OWNER_TYPE)),
        Subject::Account(account) => store::accounts::by_identity(conn, account, false).await?.map(|account| (account.id.owner(), AccountId::OWNER_TYPE)),
    })
}
