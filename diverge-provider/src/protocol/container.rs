//! A container that is running, and what can be done with one.

use std::future::Future;

use diverge_sdk::shared::error::Error;

/// A running container, as far as this crate needs one.
///
/// What a
/// [`ContainerDeployer`](super::container_deployer::ContainerDeployer)
/// hands back. The type itself is the provider's — a process handle, a
/// name, an instance id, a struct with all three — and this is the part
/// of it this crate has to be able to reach: where its proxy answers,
/// and how to end it.
///
/// # Everything else goes through the proxy
///
/// A container carries the proxy — the deployer put it there and
/// started it before the deploy returned — and every exchange with the
/// container is an exchange with the proxy over the one WebSocket
/// dialled to it: the begin scope the proxy's asks and the agent's
/// conversation ride, the tree, a read, a
/// write. All of that is spoken by the executors under
/// [`container_proxy_endpoints`](diverge_sdk::container_proxy::outside), on
/// the [`Handle`](diverge_sdk::wire::client::handle::Handle) that
/// [`proxy::dial`](super::proxy::dial) makes from
/// [`address`](Self::address). So this trait names no exchange: there
/// was a version that did — MCP asks and answers, the agentic loop, a
/// postgres pair, the civilization connection, the filetree, reads and
/// writes, each a method with its own streams — and every one of them
/// was the proxy's protocol restated as a trait, to be implemented by
/// dialling the proxy. The dial is the whole of it, so the address is
/// the whole of it.
///
/// # But for what the container cannot say of itself
///
/// Three exchanges are not the proxy's: [`exited`](Self::exited),
/// [`memory_usage`](Self::memory_usage) and
/// [`disk_usage`](Self::disk_usage). How much a container is using is
/// measured by whatever runs it, from outside it, and nothing inside
/// can be asked: a container sees the whole disk it shares where no
/// quota holds it to its own, and cannot tell what it wrote from what
/// its image shipped; nor can it say that it ended. So these are methods here, and the only
/// ones the runtime itself answers.
///
/// # Why an address is a method and never a field
///
/// Because how a provider reaches a container's port is the
/// provider's: published to a loopback port it picked, routed to a
/// bridge address, something a cloud runtime does that resembles
/// neither. The deploy is the only thing that learned which, and this
/// is where that fact is kept.
///
/// # `Send` and `Sync`
///
/// Because a scope is served by more than one task — one reading the
/// caller's channels, one relaying the proxy's asks, one pumping an
/// answer — and a container is reached from any of them, behind a
/// shared reference.
///
/// Which is also why every method takes `&self`. Nothing here consumes
/// a container, including [`stop`](Self::stop): it is stopped while
/// whatever is holding it still holds it, and dropping it afterwards is
/// a separate act that this crate does not define.
pub trait Container: Send + Sync {
    /// Where the proxy inside it answers, as this provider reaches it.
    ///
    /// The URL [`proxy::dial`](super::proxy::dial) takes —
    /// `ws://host:port`, dialled as given at its root path — naming
    /// the container's
    /// [`OUTSIDE_PORT`](diverge_sdk::container_proxy::outside::OUTSIDE_PORT)
    /// however the runtime made it reachable. A fact the deploy
    /// learned, so it cannot fail and need not wait.
    fn address(&self) -> &str;

    /// End it.
    ///
    /// The container is gone when this resolves: as far as the
    /// provider's runtime is concerned, that container is done.
    /// Infallible, because there is nothing a handler could do with
    /// the failure — the scope is ending either way, and a container a
    /// runtime would not stop is the provider's to notice.
    ///
    /// # What it does to the scope is not this
    ///
    /// A scope ends when its provider finishes it, and stopping a
    /// container is one of the things that leads to that. This does not
    /// send a frame and does not know there is one to send.
    fn stop(&self) -> impl Future<Output = ()> + Send;

    /// The status its program exited with, as this provider's runtime
    /// says; [`None`] while it runs, and where the runtime would not
    /// say. Asked once a container failed to come up, to say why.
    fn exited(&self) -> impl Future<Output = Option<i64>> + Send;

    /// How much memory it is using now, in BYTES, as this provider's
    /// runtime counts it. Whether that leaves out what the kernel
    /// would give up when asked — file cache — is the runtime's own.
    ///
    /// Asked only where the provider holds `memory_usage` out. A
    /// failure is the wire's error, said to the caller as it is: a
    /// container that is gone, a runtime that would not answer.
    fn memory_usage(&self) -> impl Future<Output = Result<u64, Error>> + Send;

    /// How much of its own disk it is using now, in BYTES: what it
    /// has written to its own writable layer, without its image.
    ///
    /// Asked only where the provider holds `disk_usage` out. A
    /// failure is as [`memory_usage`](Self::memory_usage)'s.
    fn disk_usage(&self) -> impl Future<Output = Result<u64, Error>> + Send;
}
