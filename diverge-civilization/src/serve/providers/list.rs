//! Listing providers, and keeping the list.

use std::future::Future;

use diverge_sdk::civilization::endpoints::providers::list::client::request::{self, Filter};
use diverge_sdk::civilization::endpoints::providers::list::server::response::{Frame, Provider};
use diverge_sdk::shared::Identity;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::get::report;
use crate::civilization::{Civilization, Kind};
use crate::judge::filter;
use crate::serve::stream::{self, Source};
use crate::serve::reply;
use crate::store;

/// Send the list and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// Every provider the configuration accepts that the request's filter
/// lets through, in the configuration's order, the first `count` of them,
/// one frame each, then the word that the listing is whole — and from
/// then on each provider changed as the connections change, until the
/// client cancels.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Civilization) -> Result<(), store::Error> {
    let source = Listed {
        civilization,
        filter: &frame.filter,
    };
    stream::listing(scope, civilization, &[Kind::Providers], frame.count, &source, Frame::from).await
}

/// The providers as the filter lets them through now.
struct Listed<'a> {
    civilization: &'a Civilization,
    filter: &'a Filter,
}

impl Source for Listed<'_> {
    type Key = Identity;
    type Item = Provider;
    type Error = store::Error;

    fn read(&self) -> impl Future<Output = Result<Vec<(Identity, Provider)>, store::Error>> + Send {
        async move {
            let records = self.civilization.providers.all();
            let mut listed = Vec::with_capacity(records.len());
            for record in records.iter() {
                let provider = report(self.civilization, record).await;
                if filter::providers::test(self.filter, &record.identity, provider.status.connected(), record.enabled) {
                    listed.push((record.identity.clone(), provider));
                }
            }
            Ok(listed)
        }
    }
}
