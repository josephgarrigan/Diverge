//! What this provider supplies from the host it runs on.
//!
//! [`protocol`](crate::protocol) holds the socket's scopes, reads every
//! request, and serves every endpoint; what it cannot supply is what a
//! provider IS — a place to run containers, an image Store, a
//! registry, and a judgment about who may connect — and this module
//! supplies those, as the protocol's five provider-side traits, the
//! handshake's [`Authenticator`](diverge_sdk::wire::handshake::Authenticator),
//! and the registry its runtime pulls from:
//!
//! | trait | supplies |
//! |-------|----------|
//! | `ContainerDeployer` | a container, running, with the proxy inside and port 14979 reachable |
//! | `Container` | the address of that proxy, and the stop |
//! | `ImageManager` | the Store: the images every identity owns on this provider, by digest, one copy of each blob for every owner |
//! | `OciStore` | whether the image a caller's pull names is held for it — its Store, or a registry the provider uses, and never the cache — and the image served and proven from there, fetched through from a registry |
//! | `CapacityReporter` | how much a caller may still use: the Store's room and what remains of the two caps |
//! | `Authenticator` | the provider's token at an issuer, and whether a peer's token is one it serves |
//!
//! This is ONE provider, not the only one. The specification binds any
//! provider; this module is an implementation that conforms to it, on
//! one host with podman, and another may take [`protocol`](crate::protocol)
//! and supply its own.
//!
//! Here is where the implementation goes; [`container_deployer`],
//! [`image_manager`] — the `OciStore` as well as the `ImageManager` —
//! [`capacity_reporter`] and [`authenticator`] supply the six, every
//! method of each written. [`image_registry`] is the registry podman
//! pulls from, one random token per pull, from the Store or read
//! through to a run's caller; [`registry_client`] the minimal OCI
//! Distribution client a push and a pull fetch from a registry with. [`tools`] is every program the provider runs — podman and
//! `ssh` — and
//! the one way it runs them. What the provider is told is the
//! one `provider.yaml`, [`crate::config`], read from the root the
//! provider finds; the provider keeps its state under
//! `<root>/provider/`.
//! [`expose`] is the exposing port: plain HTTP on a port of its own,
//! every request forwarded to what a connected identity exposed there.
//! [`serve`] is the provider running: the pieces built once, a
//! WebSocket accepted on its port or dialled to each peer it is told
//! of, every connection handed to the protocol's dispatch, and the
//! stop.

mod limit;

pub use limit::*;

pub mod authenticator;
pub mod capacity_reporter;
pub mod container_deployer;
pub mod expose;
pub mod image_manager;
pub mod image_registry;
pub mod registry_client;
pub mod relocate;
pub mod serve;
pub mod tools;
