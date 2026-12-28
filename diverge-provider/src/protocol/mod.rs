//! The provider half of the provider protocol: what a provider
//! supplies, and the dispatch that consumes it.
//!
//! Everything in [`endpoints`](diverge_sdk::provider::endpoints) is a
//! message. This is the part that does something with one. It sits on
//! the frame-level [`server`](diverge_sdk::wire::server): a
//! [`Session`](diverge_sdk::wire::server::session::Session) yields the
//! scopes a caller opens with the bytes that opened each, and
//! [`handle`] reads those bytes as the provider's requests and serves
//! every one. A [`Container`](container::Container) is an address and
//! a way to stop it, and every exchange with one is spoken over the
//! one WebSocket [`proxy`] dials to that address, in the frames of
//! [`container_proxy::outside`](diverge_sdk::container_proxy::outside) —
//! the SDK's own wire, with a provider's server as its client,
//! and nothing the provider has to speak. Whatever else the provider
//! does to reach a container is on its side of that line.
//!
//! # Every endpoint is handled, and [`handle`] wires them together
//!
//! This module's [`handle`] is the dispatch in front of the endpoint
//! handlers: it reads each request a [`Session`](diverge_sdk::wire::server::session::Session)
//! yields, decides which endpoint it belongs to, and spawns that
//! endpoint's handler with the decoded request. One call per
//! connection is a provider's whole loop.
//!
//! The image store's merge and delete,
//! [`info`](diverge_sdk::provider::endpoints::info) and
//! [`capacity`](diverge_sdk::provider::endpoints::capacity) answer and
//! finish, which is the whole of what those endpoints do; the image
//! listing stays open until the caller cancels, as a pull does, and a
//! push until it ends. The two
//! [`containers`](diverge_sdk::provider::endpoints::containers) runs serve for as
//! long as their containers run: each brings its container up,
//! answers its id, and then carries the container's asks out and the
//! caller's channels in until it ends. Every endpoint is handled.
//!
//! # And what a provider supplies
//!
//! Six traits and four types, which are what this half asks FOR
//! rather than provides. They mirror the ones [`client`](diverge_sdk::wire::client)
//! supplies: something a provider implements, so that the parts this
//! crate cannot know are somebody else's.
//!
//! [`container_deployer`] is the first — where a container actually
//! runs.
//!
//! It is generic across the two endpoints that put a container
//! somewhere, because they differ in what goes in one and not in how
//! one is deployed. What it is handed is a [`deployment`] and the
//! caller it is for,
//! because deploying is the most consequential thing a provider does on
//! somebody's behalf and every question worth asking about it needs to
//! know whose. What it
//! hands back is a [`container`] — whatever that provider holds a
//! running container by, with the two things only the deploy learned:
//! where the proxy it started inside answers, and how to end it.
//!
//! [`Authenticator`](diverge_sdk::wire::handshake::Authenticator) is
//! the second, and lives with the wire, being the wire's own handshake
//! rather than this protocol's: every other trait is asked things on
//! behalf of a caller, and this is the one that decides who the caller
//! IS. The handshake is made before [`handle`], by the host, because a
//! token belongs to the connection and not to any scope on it; what
//! [`handle`] receives is the caller's verified identity.
//!
//! [`image_source`] is no trait but what a provider takes an image
//! FROM the caller with: the run scope's channels to the caller — or a
//! push's — asking by digest for a manifest, a blob, and the proof of
//! possession of
//! [`prove`](diverge_sdk::shared::containers::oci::prove), which is
//! the one thing only this crate can be. [`caller`] is what a run hands
//! the deployer beside the image: whether the caller holds it, asked on
//! the scope, and its source. Where a provider keeps what it takes, and
//! how its runtime pulls it, are the provider's: this crate serves no
//! HTTP.
//!
//! [`image_manager`] is the third: the Store, the images a caller OWNS
//! on the provider, each by its digest — listed,
//! pushed, merged, published and destroyed by the store endpoints of
//! [`images`](diverge_sdk::provider::endpoints::images). A
//! [`progress`] is one thing a push or a publish says as it goes, or
//! how one ended.
//! An image an identity owns is one the provider holds for that
//! identity and for nobody else, which the OCI store and the deployer a provider supplies beside this are bound to.
//!
//! [`oci_store`] is the fourth: the one image an `images::read` scope
//! names, opened for the caller — from its Store, or from a registry
//! the provider uses that one of the image's references names — its
//! opening the answer to whether the image is held, and then served
//! to the caller's own asks for its manifests, its blobs and its proof
//! of possession until the scope ends: the run's OCI asks the other
//! way round, so a caller can carry an image from one provider to a
//! run on another, or answer another provider's nonce check with no
//! image byte moving. The mirror of the caller half's `OciStore`.
//!
//! [`directory`] is a type: every container the provider is running,
//! by id, shared across connections — because a transfer names a
//! container its runner may have started on another socket, and has
//! to find the connection to its proxy.
//! [`exposures`] is
//! another: every path exposed through the provider, by its
//! identity's base URL, which an `expose::run` on any connection
//! enters and the provider's own listener finds — the listener
//! being the provider's, since this crate serves no HTTP. [`changes`] is the
//! third: the word that a caller's image
//! changed, which the listings open on any connection hear.
//! [`generations`] is the fourth: every connection being served, by
//! its identity, and the generation each stated — an identity is
//! served over any number of connections at once, and a
//! [`generation`](diverge_sdk::provider::endpoints::generation)
//! stated on one is what ends those of a generation before.
//!
//! Nothing implements any of them, and all are consumed:
//! [`oci_store`] by
//! [`images::read`](diverge_sdk::provider::endpoints::images::read)'s
//! handler, [`image_manager`] by the store endpoints', and
//! [`container_deployer`] by the two run handlers of
//! [`containers`](diverge_sdk::provider::endpoints::containers)
//! — the scopes that put a container somewhere.
//!
//! [`info`](diverge_sdk::provider::endpoints::info) has a handler too and asks
//! for one value: the
//! [`Capabilities`](diverge_sdk::provider::endpoints::info::server::response::Capabilities)
//! the provider holds out, which it answers beside a compile-time
//! version and which every handler of an optional part of the
//! protocol enforces — the image store's own; the pull, which a
//! Store or a registry listed enables; and the
//! runs, each answering the refusal the wire defines where the
//! capability is absent.
//!
//! [`capacity`](diverge_sdk::provider::endpoints::capacity) asks for
//! three numbers, through a [`capacity_reporter`], the sixth: how much
//! the caller may still use of the client image store, the memory cap
//! and the containers' overlay cap, as of now — what the provider counts, which this
//! crate cannot.
//!
//! [`proxy`] faces the other way: not something a provider supplies,
//! but the one thing this crate dials — the proxy inside a container,
//! at the address a deployer reported. What comes back is the
//! frame-level client's [`Handle`](diverge_sdk::wire::client::handle::Handle),
//! and every executor under
//! [`container_proxy_endpoints`](diverge_sdk::container_proxy::outside)
//! takes it and opens the scope it serves, which is how a provider
//! answers what a container asks and asks what it wants to know.
//!
//! And in front of all of them stands [`handle`]: take a
//! [`Session`](diverge_sdk::wire::server::session::Session), the connection's identity and
//! address, and the capabilities above, and every scope the client
//! opens is read, routed and served in a task of its own until the
//! connection ends. One call per connection is the whole of a
//! provider's loop.

pub mod caller;
pub mod capacity_reporter;
pub mod changes;
pub mod container;
pub mod container_deployer;
pub mod deployment;
pub mod directory;
pub mod endpoints;
pub mod exposures;
pub mod generations;
pub mod handle;
pub mod image_info;
pub mod image_manager;
pub mod image_source;
pub mod keepalive;
pub mod oci_store;
pub mod progress;
pub mod proxy;
pub mod release;
pub mod singles;
