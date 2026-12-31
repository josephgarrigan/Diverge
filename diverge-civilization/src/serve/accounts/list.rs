//! Listing accounts, and keeping the list.

use std::future::Future;

use diverge_sdk::civilization::endpoints::accounts::list::client::request::{self, Filter};
use diverge_sdk::civilization::endpoints::accounts::list::server::response::{Account, Frame};
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::judge::{Who, filter};
use crate::serve::stream::{self, Source};
use crate::serve::reply;
use crate::store::{self, accounts};
use diverge_sdk::shared::Identity;

/// Send the list and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    if let Err(error) = serve(&scope, frame, who, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// Every account the request's filter lets through, oldest created first,
/// the first `count` of them, one frame each, then the word that the list
/// is whole — and from then on each account added, changed or removed as
/// the records and the connections change, until the client cancels.
/// Whether a client is connected is read afresh at every change.
async fn serve(scope: &ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) -> Result<(), store::Error> {
    let asker = {
        let mut conn = civilization.store.acquire().await?;
        who.identity(&mut conn).await?
    };
    let source = Listed {
        civilization,
        filter: &frame.filter,
        asker: asker.as_ref(),
    };
    stream::listing(scope, civilization, &[Kind::Accounts], frame.count, &source, Frame::from)
    .await
}

/// The accounts as the caller may list them now.
struct Listed<'a> {
    civilization: &'a Civilization,
    filter: &'a Filter,
    /// Whom `self` lets through: the caller, an account.
    asker: Option<&'a Identity>,
}

impl Source for Listed<'_> {
    type Key = Identity;
    type Item = Account;
    type Error = store::Error;

    fn read(&self) -> impl Future<Output = Result<Vec<(Identity, Account)>, store::Error>> + Send {
        async move {
            let all = {
                let mut conn = self.civilization.store.acquire().await?;
                accounts::all(&mut conn).await?
            };
            let connected = self.civilization.live.connected().await;
            Ok(all
                .iter()
                .map(|account| (account, connected.contains(&account.id)))
                .filter(|(account, connected)| filter::accounts::test(self.filter, account, *connected, self.asker))
                .map(|(account, connected)| (account.identity.clone(), account.report(connected)))
                .collect())
        }
    }
}
