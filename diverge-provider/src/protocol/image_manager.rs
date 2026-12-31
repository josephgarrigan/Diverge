//! The Store: the images a caller owns on the provider, by digest, and
//! the verbs that gain, describe and give up an ownership.

use diverge_sdk::shared::Identity;
use std::future::Future;
use std::pin::Pin;

use futures_util::Stream;

use super::image_source::ImageSource;
use super::progress::{Merging, Publishing, Pushing};
use diverge_sdk::provider::endpoints::images::delete::server::response::Deletion;
use diverge_sdk::provider::endpoints::images::list::server::response::Image;
use diverge_sdk::provider::endpoints::images::merge::client::request::Part;
use diverge_sdk::provider::endpoints::images::publish::client::request::Credential;
use diverge_sdk::shared::containers::request::Image as Wanted;
use diverge_sdk::shared::containers::request::Reference;

/// Ends once whoever asked is gone, or cancelled: what stops a
/// [`publish`](ImageManager::publish).
pub type Gone = Pin<Box<dyn Future<Output = ()> + Send>>;

/// The Store: one per caller, of the images it owns, each by its
/// manifest digest alone.
///
/// The store endpoints of
/// [`images`](diverge_sdk::provider::endpoints::images) are verbs over
/// one thing, and this is the thing: what a listing reports, what a
/// push or a merge adds and a delete takes away. An image is never acted on in place, so there is no
/// second trait for the thing a digest resolves to.
///
/// # Every method takes a `client_identity`
///
/// Because the STORE is the caller's: what one identity owns is not
/// listed to, run from or deleted by another.
/// Two identities owning one digest each own it. The identity
/// is an argument so that ONE manager serves every caller on every
/// connection.
///
/// # Ownership is proven when it is gained
///
/// A push from a registry the provider
/// uses takes the registry's bytes, verified against the digest; a
/// push from the caller ends with the nonce check of
/// [`prove`](diverge_sdk::shared::containers::oci::prove) over the
/// provider's own copy, whether or not a byte moved, and only a pass
/// is an ownership. A digest the caller owns already is never pushed:
/// it is [`Pushing::Exists`].
///
/// # An image owned is an image held, for its owner
///
/// The [`OciStore`](super::oci_store::OciStore) and the
/// [`ContainerDeployer`](super::container_deployer::ContainerDeployer)
/// a provider supplies beside this treat an image an identity owns as
/// one the provider holds for that identity — a pull naming its
/// digest is held, served and proven, a run naming it runs it from
/// the Store with no nonce check — and as not there for any other
/// identity, unless that identity owns the same digest itself.
///
/// # No eviction, and a capacity
///
/// Nothing a caller owns is removed but by its
/// [`delete`](Self::delete). The Store has a capacity, and a
/// [`push`](Self::push) or a [`merge`](Self::merge) it has no room for
/// ends in insufficient capacity — an answer, not an error — with
/// nothing owned. What the capacity is, and how the provider keeps the
/// bytes, are the provider's.
pub trait ImageManager: Send + Sync {
    /// Whatever this provider's Store fails with: flattened into the
    /// protocol's error by the handler, at the point where a frame is
    /// written. `Send + 'static` because it crosses tasks.
    type Error: Send + 'static;

    /// Which images this caller owns. Empty is a caller with no
    /// image, which is where every caller starts. Nothing here sorts:
    /// a [`digest`](Image::digest) is the handle.
    fn list(
        &self,
        client_identity: &Identity,
    ) -> impl Future<Output = Result<Vec<Image>, Self::Error>> + Send;

    /// What [`push`](Self::push) hands back: every blob taken from the
    /// caller, then exactly one end — see [`Pushing`] — or the
    /// provider's error. `'static`, since the handler polls it for the
    /// push's life.
    type Push: Stream<Item = Result<Pushing, Self::Error>> + Send + 'static;

    /// Take the image `image` names into this caller's Store: from a
    /// registry the provider uses when one
    /// serves it, else from the caller through `source`, ending with
    /// the nonce check, holding the `platforms` named of it. The order and the answers are the endpoint's —
    /// see [`push`](diverge_sdk::provider::endpoints::images::push).
    fn push(
        &self,
        client_identity: &Identity,
        image: &Wanted,
        platforms: &[String],
        source: ImageSource,
    ) -> impl Future<Output = Self::Push> + Send;

    /// Make one image of the platforms `parts` name, each taken from
    /// an image the caller holds, and own it. How
    /// it ended is the [`Merging`]; [`Err`] is the Store as it was.
    /// See [`merge`](diverge_sdk::provider::endpoints::images::merge).
    fn merge(
        &self,
        client_identity: &Identity,
        parts: &[Part],
    ) -> impl Future<Output = Result<Merging, Self::Error>> + Send;

    /// What [`publish`](Self::publish) hands back: every blob the
    /// registry took, then exactly one end — see [`Publishing`] — or
    /// the provider's error. `'static`, since the handler polls it for
    /// the publish's life.
    type Publish: Stream<Item = Result<Publishing, Self::Error>> + Send + 'static;

    /// Send the caller's image under `digest` to the repository
    /// `reference` names, with `tags`, writing as `credential`, until
    /// `gone`, which stops it where it is. The
    /// order and the answers are the endpoint's — see
    /// [`publish`](diverge_sdk::provider::endpoints::images::publish).
    fn publish(
        &self,
        client_identity: &Identity,
        digest: &str,
        reference: &Reference,
        tags: &[String],
        credential: Option<&Credential>,
        gone: Gone,
    ) -> impl Future<Output = Self::Publish> + Send;

    /// Give up the caller's ownership of the image under `digest`, or,
    /// where `platforms` names any, of those platforms of it.
    ///
    /// [`Deletion::Deleted`] is the ownership gone, or the platforms
    /// named; [`Deletion::InUse`] is a running container running the
    /// image, and nothing changed; [`Deletion::PlatformNotHeld`] is a
    /// platform named that the caller does not hold of it, and nothing
    /// changed; [`None`] is a digest the caller owns no image by.
    /// [`Err`] is the Store as it was.
    fn delete(
        &self,
        client_identity: &Identity,
        digest: &str,
        platforms: &[String],
    ) -> impl Future<Output = Result<Option<Deletion>, Self::Error>> + Send;
}
