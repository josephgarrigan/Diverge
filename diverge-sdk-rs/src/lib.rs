//! The Diverge SDK: one crate for everything that crosses a Diverge
//! wire.
//!
//! | module | what it is |
//! |--------|------------|
//! | [`wire`] | one WebSocket, nine-byte frames, scopes and channels, the encode/decode contract, and the frame-level cores of both halves — what every protocol here is spoken over |
//! | [`shared`] | the shapes more than one endpoint is made of: the one error, what a container asks and is answered, filetrees, MCP |
//! | [`provider`] | the provider protocol: its thirty-two endpoints, the caller half, and the frames a provider answers with — the normative artifact of the specification; the provider half itself is the `diverge-provider` crate's |
//! | [`civilization`] | the civilization protocol: its endpoints, over the same wire |
//! | [`container_proxy`] | the proxy beside every container's program, from both sides: [`outside`](container_proxy::outside), the WebSocket a provider opens into it; [`inside`](container_proxy::inside), the loopback the program dials it on |
//! | [`file_lock`] | one exclusive lock per file across processes, let go on drop — how Diverge programs take turns at a directory; nothing of it crosses a wire |
//! | [`postgres_supervisor`] | the two lines a civilization and the `diverge-postgres` it runs beside itself exchange over that program's stdio: the ready line out, the shutdown line in |
//! | [`process`] | how a Diverge program spawns another: with no console window, on the one host that would open one; nothing of it crosses a wire |
//! | `identities` | with the `identities` feature: the host's OpenID Connect identities, `<root>/identities/<issuer>/<subject>.json`, each signed in by the device code and kept fresh by its refresh token |
//! | [`identity_diverge_network`] | the host's accounts at `identity.diverge.network`, `<root>/identity.diverge.network/<issuer>.<id>.json`, each a user of the issuer of its own sign-in — GitHub, Google — signed in there by the device code, and what each asks of `identity.diverge.network` as itself |
//! | `tauri_proxy` | with the `tauri-proxy` feature: the commands a Tauri app registers so its page speaks to a civilization through the TypeScript SDK's proxy handle |
//!
//! # Nothing is optional, but two things
//!
//! Every half of every protocol compiles for every dependent — a
//! caller carries the civilization's frames it never serves, a program
//! inside a container carries the wire it never speaks — so that
//! nothing a reader names is behind a flag and no two builds of this
//! crate disagree about what exists. What that costs is compile time;
//! what it buys is one crate that is the same crate everywhere.
//!
//! The `identities` feature adds `identities`: the OpenID Connect
//! identities a host's programs present the tokens of, one file each.
//! It is behind a flag because nothing inside a container holds an
//! identity.
//!
//! The `tls` feature, on by default, is HTTPS for the clients that
//! dial out of a host — an issuer, its key set, the identity service —
//! by rustls, on the platform's certificate store. It adds no item. A
//! program's own clients that share this crate's `reqwest` have it
//! too. What a program inside a container speaks to the proxy beside
//! it with is plain HTTP on the loopback either way, and loads no
//! certificate store, so an image need carry none. The container proxy
//! builds without it.
//!
//! The `tauri-proxy` feature adds `tauri_proxy`: Tauri commands, and
//! nothing of any protocol. It is behind a flag because Tauri is a
//! GUI framework that does not build where most dependents do — the
//! images that run inside containers have no windowing system — and
//! every rule it keeps is in [`wire::proxy`], which every build has.
//! The proxy presents a token, so it brings `identities`.
//!
//! # More than one wire format
//!
//! There is no single serialization for these protocols, and there is
//! no flag anywhere that says which one applies. Each payload states
//! its own, by implementing [`Encode`](wire::encode::Encode) and
//! [`Decode`](wire::decode::Decode) — so the format is a property of
//! the type, settled where the type is defined, and no caller chooses
//! it.
//!
//! It differs by channel because the obligations differ. What crosses
//! an MCP channel is JSON, because that channel relays JSON-RPC and
//! has to hand it on byte-identical. Nothing else carries that
//! obligation, and paying JSON's cost for a filetree event would be
//! paying it for nothing.
//!
//! # What a schema cannot say
//!
//! Every type here describes one message. A stream is a *sequence* of
//! messages, and its ordering and cardinality rules are not
//! expressible in JSON Schema — a schema constrains a document, not a
//! trajectory. Rules of that kind belong in the prose specification,
//! and are enforced by construction in the halves here so an author
//! cannot violate a requirement that only a document states.

pub mod container_proxy;
pub mod civilization;
pub mod file_lock;
#[cfg(feature = "identities")]
pub mod identities;
pub mod identity_diverge_network;
pub mod postgres_supervisor;
pub mod process;
pub mod provider;
pub mod shared;
#[cfg(feature = "tauri-proxy")]
pub mod tauri_proxy;
pub mod wire;

/// The most bytes one frame of content carries, anywhere in this
/// crate — a container file read out or written in, a transfer's
/// chunk, a blob's piece, a database's bytes. Content larger than this
/// leaves as adjacent frames, and a receiver appends each to the one
/// before. A frame carrying more is not read by anyone: its content's
/// `decode` refuses it, and the stream it is on fails. One number, at
/// the root, so no two paths can disagree.
pub const CHUNK_SIZE: usize = 64 * 1024;

/// The most bytes one whole value takes, anywhere in this crate: every
/// frame's body that is not content under [`CHUNK_SIZE`] — a JSON value,
/// a postcard one, a manifest — as it is written, less the tags and the
/// header before it. A value is never split, so one larger is not sent:
/// where a program may produce one, the frame has a `TooLarge` to say so
/// with. Nor is one read: see [`wire::decode::json`](crate::wire::decode::json).
pub const MAX_VALUE_SIZE: usize = 64 * 1024 * 1024;

/// The most bytes one WebSocket message takes, which every socket is
/// opened with: see [`wire::connection::config`](crate::wire::connection::config).
/// A backstop, above every frame there is — the largest is a log's
/// entry that holds two values — since a message over it ends the whole
/// connection.
pub const MAX_MESSAGE_SIZE: usize = 160 * 1024 * 1024;

/// How many frames a sender may have on one stream that its reader's
/// consumer has not yet taken: the room every stream opens with — see
/// [`credit`](crate::wire::credit). With [`CHUNK_SIZE`] it bounds what
/// one stream may have in flight, `AHEAD × CHUNK_SIZE`, which is what
/// its throughput is per round trip.
pub const AHEAD: u32 = 64;
