//! What the provider asks a caller for on its own account.

/// The provider's own asks, before the container's: what a run
/// handler needs from the caller that no container asked for. The
/// two authorizations are not here: they are the tools family's
/// alone, asked by a connect and a listing rather than by the run
/// handler, and built as that family's own ask. Each
/// family carries these as its own frame type — see
/// [`Runs::Ask`](super::family::Runs::Ask), which every one converts
/// into — so the machinery names them once, here, and a family says
/// how they are spelled.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Own<'a> {
    /// A manifest of an image the caller holds, by digest.
    OciManifest(&'a str),
    /// A blob of such an image, by digest.
    OciBlob(&'a str),
    /// Whether the caller holds an image, by its digest and
    /// references, and under what name.
    OciHas(&'a diverge_sdk::shared::containers::request::Image),
    /// The proof that the caller holds an image: the nonce check of
    /// [`prove`](diverge_sdk::shared::containers::oci::prove).
    OciProve(&'a diverge_sdk::shared::containers::oci::prove::request::Request),
    /// A civilization connection the proxy announced, by an id of this
    /// end's own. See
    /// [`civilization`](diverge_sdk::shared::containers::civilization).
    Civilization(u32),
    /// This end's half of a database connection, by the id it minted,
    /// and the scope the container's driver dialled, as the proxy
    /// said it.
    Postgres(u32, diverge_sdk::container_proxy::inside::Scope),
}
