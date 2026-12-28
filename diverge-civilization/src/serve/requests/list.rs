//! Listing the requests made of the caller, and keeping the list.

use std::future::Future;
use std::sync::Arc;

use diverge_sdk::civilization::endpoints::requests::RequestId;
use diverge_sdk::civilization::endpoints::requests::list::client::request;
use diverge_sdk::civilization::endpoints::requests::list::server::response::{Frame, Request};
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::eligible;
use crate::civilization::{Civilization, Kind};
use crate::judge::{Standing, Who};
use crate::requests::Party;
use crate::serve::reply;
use crate::serve::stream::{self, Source};
use crate::store;

/// Send the list and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    if let Err(error) = serve(&scope, frame, who, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// One `Forbidden` for an account that is one no more; else every
/// request pending that is made of the caller, oldest first, the first
/// `count` of them, then the word that the list is whole — at once
/// where there is none — and from then on each one added as it comes to
/// be made of the caller and removed as it is answered, taken back, or
/// made of the caller no more, until the client cancels. No grant is
/// asked. The list is read again at every word of requests, and of the
/// records a party is judged by: accounts, roles, agents, tools.
async fn serve(scope: &ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<(), store::Error> {
    let party = Party::of(&who);
    let standing = {
        let mut conn = civilization.store.acquire().await?;
        Standing::of(&mut conn, who).await?
    };
    if standing.is_none() {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    }
    let source = Pending { civilization, party };
    stream::listing(scope, civilization, &[Kind::Requests, Kind::Accounts, Kind::Roles, Kind::Agents, Kind::Tools], frame.count, &source, Frame::from).await
}

/// The requests pending that are made of one party, by id.
struct Pending<'a> {
    civilization: &'a Arc<Civilization>,
    party: Party,
}

impl Source for Pending<'_> {
    type Key = RequestId;
    type Item = Request;
    type Error = store::Error;

    /// Every row whose creator's scope is open — rule 1 of
    /// [`Asking`](crate::requests::Asking) — and which is made of the
    /// party, by its creator's grants as they were at the create.
    fn read(&self) -> impl Future<Output = Result<Vec<(RequestId, Request)>, store::Error>> + Send {
        async move {
            let mut conn = self.civilization.store.acquire().await?;
            let mut listed = Vec::new();
            for pending in store::requests::all(&mut conn).await? {
                let Some(asker) = self.civilization.live.requests.get(&pending.id).await else {
                    continue;
                };
                if !eligible(&mut conn, self.civilization, &self.party, &pending.to, &asker.standing).await? {
                    continue;
                }
                listed.push((
                    pending.id.clone(),
                    Request { id: pending.id, request: pending.request, respondable: pending.respondable, from: pending.creator, created: pending.created },
                ));
            }
            Ok(listed)
        }
    }
}
