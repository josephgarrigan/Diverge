//! How far a provider's listing has come.

/// How far a provider's listing has come.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Whole {
    /// What there was when the listing opened is still arriving.
    Listing,
    /// The provider said the listing is whole; every change since is
    /// in the mirror.
    Listed,
    /// The listing ended in the provider's error, or short: the
    /// mirror is not to be trusted until the provider connects and
    /// lists again.
    Failed(String),
}
