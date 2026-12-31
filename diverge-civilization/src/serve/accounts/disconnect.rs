//! Closing every connection a client has as an account.

use diverge_sdk::civilization::endpoints::accounts::disconnect::client::request;
use diverge_sdk::civilization::endpoints::accounts::disconnect::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::judge::Who;
use crate::serve::reply;
use crate::store::{self, AccountId, accounts};

use super::closing;

/// Answer the disconnect and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let (answer, closing) = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => (Frame::Error(reply::failure(&error)), None),
    };
    closing::answer(&scope, &answer, closing, &who, civilization).await;
}

/// The rules:
///
/// 1. **An account** of the identity named: every connection a client has
///    as it told to close.
/// 2. **No account** of it is `NotFound`.
/// 3. **The answer** is how many connections were told to close, `0`
///    where none was open; it is sent without waiting for them to end, and
///    an account may disconnect itself: see [`closing::answer`].
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<(Frame, Option<AccountId>), store::Error> {
    let mut conn = civilization.store.acquire().await?;
    // Rule 2.
    let Some(account) = accounts::by_identity(&mut conn, &frame.account, false).await? else {
        return Ok((Frame::NotFound, None));
    };
    drop(conn);
    // Rule 1.
    let closed = civilization.live.clients(account.id).await;
    Ok((Frame::Disconnected(closed as u64), Some(account.id)))
}
