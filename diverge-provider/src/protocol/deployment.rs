//! What every container asks for, whatever is going to run in it.

use indexmap::IndexMap;

/// A container to put somewhere, minus the image.
///
/// What the [`containers`](diverge_sdk::provider::endpoints::containers) family means
/// by "a container" once the differences between its kinds are set
/// aside. An agent container runs an agent, a tool container serves
/// tools — and none of that is here, because none of it changes how
/// the container is deployed.
///
/// # It is built, not passed through
///
/// No endpoint's request frame becomes one of these. A handler reads
/// its own request and fills this in — the limits as
/// the caller sent them, the environment as the handler completes it.
///
/// Which is the point. A deployer that took a request frame would take
/// one per scope, and be that many deployers.
///
/// # The image is not here
///
/// Its name and digest are arguments to
/// [`deploy`](super::container_deployer::ContainerDeployer::deploy),
/// beside the [`Caller`](super::caller::Caller) that says what the
/// caller can supply of it: together they are the whole question of
/// where the bytes come from, which is the deployer's to answer and
/// no fact of the container.
///
/// # What is deliberately absent
///
/// A plugin's `arguments` and `identity` are not container facts. The
/// endpoint already says a provider delivers them through the
/// environment "by its own reserved names", so a handler folds them in
/// and what arrives here is [`environment`](Self::environment).
///
/// Its ports are not here either, because there is exactly one and it
/// is always the same: the proxy's
/// [`OUTSIDE_PORT`](diverge_sdk::container_proxy::outside::OUTSIDE_PORT), which a
/// deployer makes reachable on every container it deploys and reports
/// as the container's [`address`](super::container::Container::address).
/// The entrypoint's own port is the proxy's to reach, on the loopback
/// inside, and nothing outside ever dials it.
///
/// A laboratory's `initial_cwd` is where an agent's shell starts, not
/// where the container's entrypoint runs — `mcp_plugin` says as much
/// about its own absence of one: "the image's own `WORKDIR` governs
/// its entrypoint".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Deployment {
    /// How much memory the container may have, in BYTES.
    ///
    /// A ceiling, not a hint. What happens at it is the provider's —
    /// the kernel kills the process, and nothing in this protocol
    /// promises the container is told first.
    pub memory: u64,
    /// How much the container may WRITE, in BYTES.
    ///
    /// Its own filesystem only: what it adds to or changes over the
    /// image it came from. The image's layers are read-only and are
    /// not counted, so a container starts at nothing however large the
    /// image is.
    pub disk: u64,
    /// The environment, name to value.
    ///
    /// Ordered, so the same environment always deploys identically,
    /// and a map rather than `KEY=VALUE` strings so one name cannot
    /// appear twice with values that contradict each other.
    ///
    /// Everything a caller asked for, plus whatever the handler added
    /// on its own account. A provider that reserves names for its own
    /// use has already applied them by the time this arrives.
    pub environment: IndexMap<String, String>,
}
