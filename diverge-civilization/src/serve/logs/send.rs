//! Reading a book, and watching it: the loop the endpoint runs once it
//! knows whose log it is.

use chrono::Utc;
use diverge_sdk::wire::encode::Encode;
use diverge_sdk::wire::frame::client::ClientFrame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use tokio::sync::watch;

use crate::civilization::Civilization;
use crate::logs::{self, Book, Filter};
use crate::serve::reply;

/// What a logs request says of the span: everything but the kinds and
/// the times, which are the [`Filter`]'s.
pub struct Span {
    /// The first `logs_index` to read.
    pub from: Option<u64>,
    /// The last `logs_index` to read.
    pub to: Option<u64>,
    /// Begin at the last this-many items the filter lets through.
    pub last: Option<u64>,
    /// How many items to send at most.
    pub count: Option<u64>,
    /// Whether to watch.
    pub watch: Option<bool>,
}

/// Rules 1 to 3 and 5 to 7: send every item of `book`'s log the span
/// holds and `filter` lets through, each as `frame` makes it, beginning
/// at the last of them where the span says so, watching `latest` if
/// asked, with `watched` sent once the history is, and the latest
/// error sent again each time it is counted; `is_cancel` reads a
/// channel request's payload. The handler finishes the scope after.
pub async fn send<B: Book, F: Encode>(
    scope: &ScopeHandle,
    civilization: &Civilization,
    book: B,
    mut latest: watch::Receiver<u64>,
    span: &Span,
    filter: &Filter,
    frame: impl Fn(B::Entry) -> F,
    watched: F,
    is_cancel: fn(&[u8]) -> bool,
) -> Result<(), logs::Error> {
    let watching = span.watch.unwrap_or(false);
    let cap = span.count.unwrap_or(u64::MAX);
    let mut sent = 0u64;
    let mut next = span.from.unwrap_or(1).max(1);
    // Rule 7.
    let mut again = logs::Again::new();
    // Rule 6: where the last of them begin, found against the client's
    // cancel, since a filter that lets little through looks far.
    if let Some(last) = span.last {
        let count = logs::count(&civilization.store, book).await?;
        let to = span.to.unwrap_or(u64::MAX).min(count);
        tokio::select! {
            start = logs::last(&civilization.store, book, next, to, last, filter) => next = next.max(start?),
            _ = cancel(scope, is_cancel) => return Ok(()),
        }
    }
    let mut live = false;
    loop {
        // Asked before the read: one begun after the clock passed
        // `created_to` finds every item there will ever be.
        let past = filter.created_to.is_some_and(|to| Utc::now() > to);
        if read_through(scope, civilization, book, span, filter, &frame, &mut again, &mut next, &mut sent, cap).await? {
            return Ok(());
        }
        if !watching || past {
            return Ok(());
        }
        // Rule 5.
        if !live {
            reply::reply(scope, &watched).await;
            live = true;
        }
        let deadline = filter.created_to.map(|to| (to - Utc::now()).to_std().unwrap_or_default());
        tokio::select! {
            changed = latest.changed() => {
                if changed.is_err() {
                    return Ok(());
                }
            }
            cancelled = cancel(scope, is_cancel) => {
                if cancelled {
                    return Ok(());
                }
            }
            () = wait(deadline) => {
                return Ok(());
            }
        }
    }
}

/// Send the error kept in `again` once more where it was counted since,
/// then every item from `next` through the log's end that `filter` lets
/// through, a page at a time, moving `next` past what was looked at;
/// `true` when nothing more can come — the count met, or
/// `logs_index_to` reached. An item sent again counts toward no
/// `count`.
async fn read_through<B: Book, F: Encode>(
    scope: &ScopeHandle,
    civilization: &Civilization,
    book: B,
    span: &Span,
    filter: &Filter,
    frame: &impl Fn(B::Entry) -> F,
    again: &mut logs::Again<B::Entry>,
    next: &mut u64,
    sent: &mut u64,
    cap: u64,
) -> Result<bool, logs::Error> {
    let to = span.to.unwrap_or(u64::MAX);
    loop {
        let page = logs::page(&civilization.store, book, again.index(), *next, to, filter).await?;
        // Rule 7.
        if let Some(counted) = again.read(page.again, page.length) {
            reply::reply(scope, &frame(counted)).await;
        }
        for item in page.items {
            // Rule 2: a count of none is met before anything is sent.
            if *sent >= cap {
                return Ok(true);
            }
            again.sent(&item, page.length);
            reply::reply(scope, &frame(item)).await;
            *sent += 1;
        }
        *next = page.next;
        if *sent >= cap {
            return Ok(true);
        }
        if !page.more {
            return Ok(span.to.is_some_and(|bound| page.length >= bound));
        }
    }
}

/// Whether the watch is over for the client: it cancelled — the one
/// channel it may open, read and never answered — or its inbox closed,
/// the client's connection gone and nobody left to send to, as
/// [`cancelled`](crate::serve::files::cancelled) ends a watch. A watch
/// waiting past a closed inbox would outlive its client until the
/// record is deleted, and hold its connection's end with it. The
/// finish is the handler's either way.
pub async fn cancel(scope: &ScopeHandle, is_cancel: fn(&[u8]) -> bool) -> bool {
    loop {
        let Some(bytes) = scope.recv_channel_request().await else {
            return true;
        };
        if let Ok(ClientFrame::ChannelRequest { payload, .. }) = ClientFrame::decode(&bytes)
            && is_cancel(payload)
        {
            return true;
        }
    }
}

/// The clock passing `created_to`, when there is one; never,
/// otherwise.
async fn wait(deadline: Option<std::time::Duration>) {
    match deadline {
        Some(deadline) => tokio::time::sleep(deadline).await,
        None => std::future::pending().await,
    }
}
