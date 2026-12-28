//! Listing the remote civilizations' records, and keeping the list.

use std::future::Future;

use diverge_sdk::civilization::endpoints::civilizations::Civilization as Record;
use diverge_sdk::civilization::endpoints::civilizations::CivilizationId;
use diverge_sdk::civilization::endpoints::civilizations::list::client::request;
use diverge_sdk::civilization::endpoints::civilizations::list::server::response::Frame;
use diverge_sdk::civilization::grant::civilizations::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::judge::{self, Standing, Who, filter};
use crate::serve::reply;
use crate::serve::stream::{self, Source};
use crate::store;

/// Send the list and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    if let Err(error) = serve(&scope, frame, who, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// One `Forbidden` with no `list` grant; else every record the request's
/// filter lets through and a grant of `list` reaches, by ID, the first
/// `count` of them, one frame each, then the word that the listing is
/// whole — and from then on each record added, changed or removed as the
/// records and their connections change, until the client cancels.
async fn serve(scope: &ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) -> Result<(), store::Error> {
    let standing = {
        let mut conn = civilization.store.acquire().await?;
        Standing::of(&mut conn, who).await?
    };
    let Some(standing) = standing else {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    };
    if !judge::civilizations::holds(&standing, Over::List) {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    }
    let source = Listed { civilization, standing: &standing, filter: &frame.filter };
    stream::listing(scope, civilization, &[Kind::Civilizations], frame.count, &source, Frame::from).await
}

/// The records as the filter and the grants let them through now.
struct Listed<'a> {
    civilization: &'a Civilization,
    standing: &'a Standing,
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
                .filter(|reported| filter::civilizations::test(self.filter, reported) && judge::civilizations::over(self.standing, Over::List, reported))
                .map(|reported| (reported.id, reported))
                .collect())
        }
    }
}
