//! Listing the remote civilizations' records, and keeping the list.

use std::future::Future;

use diverge_sdk::civilization::endpoints::civilizations::Civilization as Record;
use diverge_sdk::civilization::endpoints::civilizations::CivilizationId;
use diverge_sdk::civilization::endpoints::civilizations::list::client::request;
use diverge_sdk::civilization::endpoints::civilizations::list::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::judge::filter;
use crate::serve::reply;
use crate::serve::stream::{self, Source};
use crate::store;

/// Send the list and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// Every record the request's filter lets through, by ID, the first
/// `count` of them, one frame each, then the word that the listing is
/// whole — and from then on each record added, changed or removed as the
/// records and their connections change, until the client cancels.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Civilization) -> Result<(), store::Error> {
    let source = Listed { civilization, filter: &frame.filter };
    stream::listing(scope, civilization, &[Kind::Civilizations], frame.count, &source, Frame::from).await
}

/// The records as the filter lets them through now.
struct Listed<'a> {
    civilization: &'a Civilization,
    filter: &'a request::Filter,
}

impl Source for Listed<'_> {
    type Key = CivilizationId;
    type Item = Record;
    type Error = store::Error;

    fn read(&self) -> impl Future<Output = Result<Vec<(CivilizationId, Record)>, store::Error>> + Send {
        async move {
            let records = {
                let mut conn = self.civilization.store.acquire().await?;
                store::civilizations::all(&mut conn).await?
            };
            let connections = self.civilization.live.connections_to_civilizations().await;
            Ok(records
                .iter()
                .map(|record| record.report(connections.get(&record.id).copied().unwrap_or(0)))
                .filter(|reported| filter::civilizations::test(self.filter, reported))
                .map(|reported| (reported.id, reported))
                .collect())
        }
    }
}
