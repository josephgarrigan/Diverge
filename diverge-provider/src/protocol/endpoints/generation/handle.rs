//! Answering a generation request, from a scope and what became of
//! the statement.

use diverge_sdk::provider::endpoints::generation::server::response;
use diverge_sdk::wire::encode::{Encode, Writer};
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::protocol::generations::{Ended, Member, Stated};

/// Answer a statement that came to `stated`, and end the scope. The
/// rules:
///
/// 1. **Judged before this.** The dispatch states the generation
///    where it reads the request — see
///    [`handle`](crate::protocol::handle::handle) — so every
///    connection a greater generation ends is told before the
///    connection's next request is read. This only answers.
/// 2. **Taken is `Current`**, and the finish.
/// 3. **Stale is `Stale`, the finish, and the connection's end**, in
///    that order: the connection of `member` is told to end only once
///    both are written, so the client reads why.
/// 4. **A connection that is ending is not answered**: the scope
///    finishes with nothing before it.
pub async fn handle(scope: ScopeHandle, stated: Stated, member: Member) {
    let answer = match stated {
        Stated::Current => Some(response::Frame::Current),
        Stated::Stale(generation) => Some(response::Frame::Stale(response::Stale { generation })),
        Stated::Ended => None,
    };
    let stale = matches!(answer, Some(response::Frame::Stale(_)));
    if let Some(answer) = answer {
        let mut buffer = Vec::new();
        if answer.encode(&mut Writer::new(&mut buffer)).is_ok() {
            scope.send_response(&buffer).await;
        }
    }
    scope.send_response_finish().await;
    // Rule 3.
    if stale {
        member.end(Ended::Stale);
    }
}
