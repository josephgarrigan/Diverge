//! Listing the requests made of the caller, and keeping the list.

use std::future::Future;
use std::sync::Arc;

use diverge_sdk::civilization::endpoints::requests::RequestId;
use diverge_sdk::civilization::endpoints::requests::list::client::request;
use diverge_sdk::civilization::endpoints::requests::list::server::response::{Frame, Request};
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::eligible;
use crate::civilization::{Civilization, Kind};
use crate::judge::Who;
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

/// Every request pending that is made of the caller, oldest first, the first
/// `count` of them, then the word that the list is whole — at once
/// where there is none — and from then on each one added as it comes to
/// be made of the caller and removed as it is answered, taken back, or
/// made of the caller no more, until the client cancels. The list is read again at every word of requests, and of the
/// records a party is addressed by: accounts, agents, tools.
async fn serve(scope: &ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<(), store::Error> {
    let party = Party::of(&who);
    let source = Pending { civilization, party };
    stream::listing(scope, civilization, &[Kind::Requests, Kind::Accounts, Kind::Agents, Kind::Tools], frame.count, &source, Frame::from).await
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
    /// party.
    fn read(&self) -> impl Future<Output = Result<Vec<(RequestId, Request)>, store::Error>> + Send {
        async move {
            let mut conn = self.civilization.store.acquire().await?;
            let mut listed = Vec::new();
            for pending in store::requests::all(&mut conn).await? {
                if self.civilization.live.requests.get(&pending.id).await.is_none() {
                    continue;
                }
                if !eligible(&mut conn, &self.party, &pending.to).await? {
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
