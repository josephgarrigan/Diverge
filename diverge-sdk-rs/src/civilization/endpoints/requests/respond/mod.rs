//! Answering a request made of the caller. One request, one answer. A
//! client names a request by its id and gives its answer; the civilization
//! answers that the answer was taken, that no request pending made of
//! the caller has the id, that the request takes no answer, forbidden,
//! or that it failed, and the scope finishes. The rules:
//!
//! 1. **Made of the caller.** The request is one pending that is made
//!    of the caller, judged as a [`list`](super::list) judges it now;
//!    the caller need not have listed it.
//! 2. **The first answer is the request's.** The answer the civilization
//!    takes first ends the request: its creator is sent it, with who
//!    gave it, and every list it was in has it removed. Every later
//!    answer, given on any connection, is
//!    [`NotFound`](server::response::Frame::NotFound).
//! 3. **One that takes no answer.** A request whose `respondable` is
//!    `false` takes none, and stands as it did:
//!    [`NotRespondable`](server::response::Frame::NotRespondable).
//! 4. **No grant.** Any account, agent or tool may answer what is made
//!    of it. An account that is one no more is answered
//!    [`Forbidden`](server::response::Frame::Forbidden).
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the civilization answers, so the answer is
//! in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
