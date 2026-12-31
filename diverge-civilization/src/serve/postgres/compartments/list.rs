//! Listing compartments, and keeping the list.

use std::future::Future;

use diverge_sdk::civilization::endpoints::postgres::compartments::Compartment;
use diverge_sdk::civilization::endpoints::postgres::compartments::list::client::request::{self, Filter};
use diverge_sdk::civilization::endpoints::postgres::compartments::list::server::response::{Frame, Listed as Item};
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::judge::filter::postgres_compartments::Facts;
use crate::judge::filter;
use crate::serve::stream::{self, Source};
use crate::serve::reply;
use crate::store::postgres_compartments::{self, Holds};
use crate::store;

/// Send the list and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// Every compartment the request's filter lets through, oldest first, the
/// first `count` of them, one frame each, then the word that the list is
/// whole; and from then on each compartment added, changed or removed —
/// as records are made and deleted, as tags change, as what keeps one
/// from being deleted comes and goes, and as connections open and close —
/// until the client cancels.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Civilization) -> Result<(), store::Error> {
    let source = Listed {
        civilization,
        filter: &frame.filter,
    };
    let kinds = [
        Kind::PostgresCompartments,
        Kind::Postgres,
        Kind::Agents,
        Kind::AgentsTemplates,
        Kind::Tools,
        Kind::ToolsTemplates,
        Kind::Tools,
    ];
    stream::listing(scope, civilization, &kinds, frame.count, &source, Frame::from).await
}

/// The compartments as the caller may list them now.
struct Listed<'a> {
    civilization: &'a Civilization,
    filter: &'a Filter,
}

impl Source for Listed<'_> {
    type Key = Compartment;
    type Item = Item;
    type Error = store::Error;

    fn read(&self) -> impl Future<Output = Result<Vec<(Compartment, Item)>, store::Error>> + Send {
        async move {
            let (all, holds) = {
                let mut conn = self.civilization.store.acquire().await?;
                (postgres_compartments::all(&mut conn).await?, Holds::load(&mut conn).await?)
            };
            let open = self.civilization.live.connections().await;
            Ok(all
                .iter()
                .map(|entry| Facts {
                    entry,
                    deletable: holds.deletable(entry),
                })
                .filter(|facts| filter::postgres_compartments::test(self.filter, facts))
                .map(|facts| {
                    let connections = open.iter().filter(|(_, _, compartment, _)| *compartment == facts.entry.compartment).count();
                    (
                        facts.entry.compartment.clone(),
                        facts.entry.report(facts.deletable, u64::try_from(connections).unwrap_or(u64::MAX)),
                    )
                })
                .collect())
        }
    }
}
