//! What a client can ask a provider for.
//!
//! Each of these is one or more SCOPES — a request that opens one,
//! whatever channels either side needs inside it, and the answer that
//! comes back on channel `0`.
//!
//! | endpoint | scopes |
//! |----------|--------|
//! | [`containers`] | run an agent or a tool server in a container |
//! | [`images`] | list the images in the caller's Store, and keep the listing; push one; make one of the platforms of several; send one to a registry; destroy one; ask whether one image can be supplied, and read it: its manifests, its blobs, its proof and its DIVERGE.md |
//! | [`info`] | ask what a provider is: its version, and what it does |
//! | [`capacity`] | ask how much the caller may still use: room in the Store, memory and disk a run could reserve |
//! | [`generation`] | state which of the caller's connections are its own now, and have the provider end those of a generation before |
//! | [`expose`] | ask for the base URL the caller's exposures are beneath; expose one path beneath it, served by a container's door or by the caller |
//!
//! # The tags
//!
//! Every request names itself with one byte at the front of its
//! payload. The frame layer never reads it — it carries one kind of
//! request frame and hands the bytes on — so this is the only thing
//! telling one request from another.
//!
//! | tag | request |
//! |-----|---------|
//! | `0` | [`containers::agents::run`] |
//! | `1` | [`containers::tools::run`] |
//! | `2` | unused |
//! | `3` | unused |
//! | `4` | unused |
//! | `5` | unused |
//! | `6` | unused |
//! | `7` | unused |
//! | `8` | unused |
//! | `9` | unused |
//! | `10` | unused |
//! | `11` | unused |
//! | `12` | unused |
//! | `13` | unused |
//! | `14` | [`images::list`] |
//! | `15` | unused |
//! | `16` | unused |
//! | `17` | [`images::push`] |
//! | `18` | [`images::merge`] |
//! | `19` | [`images::publish`] |
//! | `20` | [`images::delete`] |
//! | `21` | [`images::read`] |
//! | `22` | [`info`] |
//! | `23` | [`capacity`] |
//! | `24` | [`generation`] |
//! | `25` | unused |
//! | `26` | unused |
//! | `27` | unused |
//! | `28` | unused |
//! | `29` | unused |
//! | `30` | [`expose::url`] |
//! | `31` | [`expose::run`] |
//!
//! Thirteen, grouped by endpoint and ordered within it. The two
//! container scopes lead: the agents' run and the tools' run.
//! Then the six of [`images`]: the caller's Store — list, push,
//! merge, publish, destroy; and the read scope of one
//! image, which
//! asks whether the provider can supply it and, where it can, serves
//! its manifests, its blobs, its proof and its DIVERGE.md.
//! Then [`info`], which asks what a provider is, and [`capacity`],
//! which asks what is left of it, and [`generation`], which says
//! which of the caller's connections are its own now. Last, the two
//! of [`expose`]: the base URL the caller's exposures are beneath,
//! and the exposure of one path beneath it. The five values before
//! them, `25` through `29`, stand unused: a provider once relayed
//! connections and messages between the civilizations connected to it,
//! and listed those that announced themselves, at `24` through
//! `29`, and a civilization now dials another itself. [`generation`],
//! defined after they were freed, took the lowest of them by rule
//! 3 below.
//!
//! Nothing derives meaning from adjacency, which [`info`] is the
//! proof of — it is the one a client asks FIRST and it sits near the
//! end, because tags are handed out in the order scopes were defined
//! and nothing reads them in order. The grouping is for whoever reads
//! the table. The rules of a value, from here on:
//!
//! 1. **A value is a request's for good.** No request's value
//!    changes, whatever is added or removed around it.
//! 2. **A request removed leaves its value unused.** The value is
//!    not handed to the request after it, and a payload that leads
//!    with it is no request: see
//!    [`Invalid`](ClientRequest::Invalid).
//! 3. **A request added takes an unused value**, the lowest there
//!    is, before one past the last.
//!
//! Before these rules a removed scope took its value with it and
//! the scopes after it moved down, which is how the images
//! came to sit at `14` through `21`, and [`capacity`] at `23` beside
//! [`info`]. The two of [`expose`] are at `30` and `31`. `2` through
//! `13` stand unused where a container's files and a provider's volumes
//! were once served, `15` where one image of the Store was once
//! examined, and `16` where an image was once built.
//!
//! This table is the whole allocation. Each request states its own
//! value and points here, because a value chosen in one module has to
//! be checked against every other, and no module can see the others.
//!
//! [`ClientRequest`] is the same table as a type: one variant per row,
//! in tag order, plus an
//! [`Invalid`](ClientRequest::Invalid) for a payload that is none of
//! them. It is the only place the values meet.
//!
//! # One substrate, two families
//!
//! [`containers`] is the substrate, and the two families under it are
//! told apart by what a caller says into the container: a message
//! for an agent, or MCP. Everything else a container scope carries —
//! the arguments a container is made with among it — is the same wire
//! in both, defined
//! once in [`shared::containers`](crate::shared::containers).
//!
//! # One open at a time
//!
//! One scope is held at most once per connection: the
//! whole-connection view [`images::list`]. The rules:
//!
//! 1. **One at a time.** On one connection, at most one scope of it is
//!    open at a time.
//! 2. **Refused, not queued.** A request opening a second while the
//!    first is open is answered with exactly one response, the
//!    endpoint's `AlreadyOpen`, and the finish follows it. Nothing else
//!    is done for it: nothing is listed.
//! 3. **Open until its finish.** A scope counts as open from the
//!    server reading its request until the server sends its finish.
//! 4. **Free before the finish.** The server lets the scope go before
//!    it sends the finish, so a client that reads the finish and opens
//!    another at once is never refused.
//! 5. **Per connection.** It is independent of every other connection.
//!
//! An [`expose::run`] is no such scope: one connection holds any
//! number of them open at once, each exposing a path of its own.

mod client_request;

pub use client_request::*;

pub mod capacity;
pub mod containers;
pub mod expose;
pub mod generation;
pub mod images;
pub mod info;
