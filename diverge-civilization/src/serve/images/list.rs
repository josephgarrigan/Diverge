//! Listing the images in the civilization's Stores, provider by provider,
//! and keeping the list.

use std::future::Future;

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::agent_log::Identity;
use diverge_sdk::civilization::endpoints::images::list::client::request::{self, Filter};
use diverge_sdk::civilization::endpoints::images::list::server::response::{self, Frame};
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::judge::filter;
use crate::serve::reply;
use crate::serve::stream::{self, Source};
use crate::store;
use crate::images::Whole;

/// Send the list and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// The rules:
///
/// 1. **The list.** Every provider on record, in record order, each
///    connected and its Store's listing whole, each image of its mirror by digest, filtered, the first `count`
///    sent, then the word that the list is whole — and from then on
///    each image added, changed or removed as the providers' listings,
///    the connections and the providers' records change, until the
///    client cancels.
/// 2. **Read again at every word.** The providers are read from the
///    records as they stand, so a provider's record changed — a word
///    of `Kind::Providers` — re-reads the list.
/// 3. **Nothing from what is not there.** A provider on record but not
///    connected, with no Store, or not yet listed, contributes nothing
///    until it is; one whose listing failed contributes nothing until
///    it connects and lists again.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Civilization) -> Result<(), store::Error> {
    let source = Mirrored {
        civilization,
        filter: &frame.filter,
    };
    stream::listing(scope, civilization, &[Kind::Images, Kind::Providers], frame.count, &source, Frame::from).await
}

/// The images as the caller may list them now, out of the mirrors.
struct Mirrored<'a> {
    civilization: &'a Civilization,
    filter: &'a Filter,
}

impl Source for Mirrored<'_> {
    type Key = (Identity, String);
    type Item = response::Image;
    type Error = store::Error;

    fn read(&self) -> impl Future<Output = Result<Vec<((Identity, String), response::Image)>, store::Error>> + Send {
        async move {
            let mut listed = Vec::new();
            // Rules 1 and 2: the records in their order, as they stand.
            for record in self.civilization.providers.all().iter() {
                // Rule 3.
                let Some(mirror) = self.civilization.live.store(&record.identity).await else {
                    continue;
                };
                if mirror.whole() != Whole::Listed {
                    continue;
                }
                for image in mirror.images().await {
                    let item = response::Image {
                        provider: record.identity.clone(),
                        digest: image.digest,
                        bytes: image.bytes,
                        created: DateTime::<Utc>::from_timestamp(i64::try_from(image.created).unwrap_or(0), 0).unwrap_or_default(),
                        manifest_platforms: image.manifest_platforms,
                        platforms: image.platforms,
                        references: image.references,
                    };
                    if !filter::images::test(self.filter, &item) {
                        continue;
                    }
                    listed.push(((item.provider.clone(), item.digest.clone()), item));
                }
            }
            Ok(listed)
        }
    }
}
