//! An answer, and the account's connections told to close.

use diverge_sdk::wire::encode::Encode;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::judge::Who;
use crate::serve::reply;
use crate::store::AccountId;

/// Answers, finishes the scope, and tells every connection a client has
/// as `account` to close, where there is one to close. The rules:
///
/// 1. **Another's are told first.** Whoever asked may read its answer as
///    slowly as it likes, and holds none of them open by it.
/// 2. **The caller's own are told last.** A connection told to close
///    sends nothing more, and the answer goes out on one of them.
/// 3. **Either way they are told**, though the caller be gone.
pub async fn answer<F: Encode>(scope: &ScopeHandle, answer: &F, account: Option<AccountId>, who: &Who, civilization: &Civilization) {
    let own = account.is_some() && account == who.account();
    // Rule 1.
    if let Some(account) = account
        && !own
    {
        civilization.live.disconnect(account).await;
    }
    reply::reply(scope, answer).await;
    scope.send_response_finish().await;
    // Rule 2.
    if let Some(account) = account
        && own
    {
        civilization.live.disconnect(account).await;
    }
}
