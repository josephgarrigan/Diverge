//! Exposing one path, for as long as the scope is open.
//!
//! A connector opens the scope with a path. The provider answers
//! exactly one response first: `Exposed`, and the scope stays open;
//! or one refusal, and the finish follows it. From the `Exposed` to
//! the scope's finish, every HTTP request the provider receives at
//! the exposure's URL, or beneath it, is forwarded to the connector,
//! on this scope, and the connector answers it.
//!
//! # The scope
//!
//! The rules:
//!
//! 1. **The path.** The request's `path` is one
//!    [`path::valid`](super::path::valid) states. A path that is not
//!    is refused `{"kind":"invalid"}`.
//! 2. **One exposure per path.** A request whose path the caller's
//!    identity already exposes, on this connection or on another, is
//!    refused `AlreadyExposed`. The paths of other identities are not
//!    consulted.
//! 3. **Any number at once.** One connection holds any number of
//!    these scopes open at once, each with its own path.
//! 4. **The connector serves.** The provider forwards every request
//!    to the connector and to nothing else: it sends none to a
//!    container it runs. What the connector does with a request is
//!    the connector's own.
//! 5. **The exposure is the scope.** The exposure begins with
//!    `Exposed` and ends with the scope. The scope ends at the
//!    connector's [`Cancel`](client::channel_request::Frame::Cancel)
//!    and at the end of the connector's connection. The provider
//!    sends the finish, and no response precedes it but the
//!    `Exposed`.
//! 6. **Dropped at the end.** At the scope's end the provider drops
//!    every request to the exposure that is in flight, and it
//!    answers the caller as a request not served is answered, below —
//!    `502` where the response's head has not been sent, the caller's
//!    connection closed, an upgraded one included, where it has.
//! 7. **The header removed.** The provider removes every header named
//!    [`diverge.network`](crate::shared::mcp::KEY), in any
//!    letter case, from every request it forwards.
//!
//! # A request not served
//!
//! What the provider answers a caller whose request it does not
//! serve is decided by whether the response's head has been sent to
//! the caller. The rules:
//!
//! 1. **Before the head.** The provider answers the caller with
//!    exactly one response of its own, a status with an empty body:
//!    - `404`, where the URL is not served: no exposure is open at
//!      it.
//!    - `502`, where the exposure is open and gave no response: the
//!      connector finishes its answer before a `Head`; the
//!      connector's answer is an `Error`; a frame of the answer does
//!      not decode before a `Head`; or the exposure ends while the
//!      request has no head.
//! 2. **After the head.** The provider closes the caller's
//!    connection, an upgraded one included, and sends the caller no
//!    status and nothing else.
//! 3. **No error's content.** The content of the connector's `Error`
//!    is never sent to the caller.
//! 4. **Those two statuses alone.** The provider sends the caller no
//!    response of its own but the `404` and the `502` of rule 1.
//!    Every other response a caller receives is the connector's own,
//!    forwarded.
//! 5. **Nothing else is disturbed.** A request not served ends no
//!    scope: the exposure stays open, and every other request to it
//!    continues.
//!
//! # A request
//!
//! Each HTTP request is a pair of channels on the scope, as a
//! container program's [civilization connection](crate::shared::containers::civilization)
//! is. The rules:
//!
//! 1. **The provider's half.** The provider opens one channel per
//!    request, carrying a
//!    [`server::channel_request::Frame`]: an id, and the request's
//!    head. The id is unique among the requests of the scope that are
//!    not over.
//! 2. **The head.** The head's `path` is what follows the exposure's
//!    path in the URL, query included; it begins with `/`, and is `/`
//!    alone where nothing follows. The method and the headers are the
//!    request's own, less the header rule 7 removes.
//! 3. **The answer.** The connector answers the provider's half with
//!    the response, as [`frontend::output`](crate::shared::containers::frontend::output)
//!    frames: exactly one `Head`, then zero or more `Body`; or one
//!    `Error` alone; and then it finishes the channel.
//! 4. **Declined.** A finish of the provider's half that no `Head`
//!    precedes is the request declined. The provider answers the
//!    caller `502`, as a request not served is answered.
//! 5. **The connector's half.** The connector opens at most one
//!    channel per request, a
//!    [`Request`](client::channel_request::Frame::Request) quoting the
//!    id. The provider answers it with the request's body, as
//!    [`frontend::input`](crate::shared::containers::frontend::input)
//!    frames: zero or more `Body`, then one `End`; and then it
//!    finishes the channel. It sends no `Cancel`. A request the
//!    connector opens no half for has its body read by nobody.
//! 6. **An id not open.** A `Request` quoting an id that names no
//!    request in flight, or one whose half is already open, is
//!    finished at once with no response.
//! 7. **An upgrade.** After a `Head` whose status is `101` the
//!    protocol is switched, as the frontend's rule 4 states it: each
//!    `Body` on the connector's half carries bytes the caller sends,
//!    and each `Body` on the provider's half carries bytes for the
//!    caller, until either side ends. The `End` on the connector's
//!    half follows the last of the caller's bytes.
//! 8. **The caller gone.** When the caller is gone before the
//!    response is whole, the provider finishes the connector's half
//!    with no `End`, and it goes on taking what the connector sends on
//!    the provider's half and discards it, until the connector
//!    finishes that channel or the scope ends. The provider sends the
//!    connector no cancel.
//! 9. **The scope's cancel alone.** No channel of the scope has a
//!    cancel of its own. The connector stops one request by finishing
//!    the provider's half, and every request by the scope's `Cancel`.
//!
//! Split by who SENDS: [`client`] is the connector's traffic,
//! [`server`] the provider's.

pub mod client;
pub mod server;
