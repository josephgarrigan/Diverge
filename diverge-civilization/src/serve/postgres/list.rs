//! The connections open through the database, and kept.

use std::future::Future;

use diverge_sdk::civilization::endpoints::postgres::{Connection, Holder};
use diverge_sdk::civilization::endpoints::postgres::list::client::request;
use diverge_sdk::civilization::endpoints::postgres::list::server::response::Frame;
use diverge_sdk::civilization::grant::postgres::Action;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::database;
use crate::judge::{self, Standing, Who};
use crate::serve::stream::{self, Source};
use crate::serve::reply;
use crate::store;

/// Send the list and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    if let Err(error) = serve(&scope, frame, who, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// One `Forbidden` without the `list` grant; else every connection a
/// container holds open now, oldest opened first, one frame each, the
/// container named as the database names it and the compartment the
/// connection reaches beside, then the word that the
/// list is whole — at once, when none is open — and from then on each
/// connection added as it opens and removed as it closes, until the
/// client cancels. One whose container's record is gone is not
/// listed; one whose container is renamed is changed.
async fn serve(scope: &ScopeHandle, _: request::Frame, who: Who, civilization: &Civilization) -> Result<(), store::Error> {
    let standing = {
        let mut conn = civilization.store.acquire().await?;
        Standing::of(&mut conn, who).await?
    };
    let Some(standing) = standing else {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    };
    if !judge::postgres::holds(&standing, Action::List) {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    }
    let source = Open { civilization };
    stream::listing(scope, civilization, &[Kind::Postgres, Kind::Agents, Kind::Tools], None, &source, Frame::from)
    .await
}

/// The connections open now, each by the civilization's own number for it.
struct Open<'a> {
    civilization: &'a Civilization,
}

impl Source for Open<'_> {
    type Key = u64;
    type Item = Connection;
    type Error = store::Error;

    fn read(&self) -> impl Future<Output = Result<Vec<(u64, Connection)>, store::Error>> + Send {
        async move {
            let open = self.civilization.live.connections().await;
            let mut conn = self.civilization.store.acquire().await?;
            let mut listed = Vec::with_capacity(open.len());
            for (id, held, compartment, opened) in open {
                // A container's is listed by the container, while its
                // record is there; a client's by who opened it.
                let holder = match held {
                    database::Holder::Container(key) => database::container_of(&mut conn, key).await?.map(Holder::Container),
                    database::Holder::Client(client) => Some(Holder::Client(client)),
                };
                if let Some(holder) = holder {
                    listed.push((id, Connection { id, holder, compartment, opened }));
                }
            }
            Ok(listed)
        }
    }
}
