//! What this provider holds out, read off its configuration.

use diverge_sdk::provider::endpoints::info::server::response::{Capabilities, ContainersCapabilities, ImagesCapabilities};

use crate::config::Config;
use crate::host::image_manager::manifest::host;

/// The host's capabilities, each a fact of the host:
///
/// - `containers`: the `containers` section is there, which is the
///   configuration's word on whether the host runs containers at all;
///   absent, `false`, and every agents run and tools run answered
///   `Unsupported`.
/// - `images.store`: the `images` section names a Store,
///   which is the only way the host has one.
/// - `containers`: the `containers` section, with the one platform
///   this provider runs: `linux` on the host's architecture. Its
///   `memory_usage` and `disk_usage` are the section's own two, each
///   the configuration's word on whether podman is asked for that
///   count.
/// - `images.registries`: every host of `podman.registries`, the
///   registries the host pulls from, anonymously,
///   on a provider that uses podman; on one that uses none — neither
///   a `containers` section nor an `images` section — empty, since
///   what an `images::read` asks of a registry's image is read out of
///   it by podman. So a provider without podman has neither a Store
///   nor a registry, and every `images::read` is answered
///   `Unsupported`.
/// - `expose`: the `expose` section is there, which is the
///   configuration's word on whether the host serves exposures at
///   all; absent, `false`, and every expose url and expose run
///   answered `Unsupported`.
pub fn capabilities(config: &Config) -> Capabilities {
    Capabilities {
        containers: config.containers.as_ref().map(|containers| ContainersCapabilities {
            platforms: vec![host()],
            memory_usage: containers.memory_usage,
            disk_usage: containers.disk_usage,
        }),
        images: ImagesCapabilities {
            store: config.images.is_some(),
            registries: registries(config).to_vec(),
        },
        expose: config.expose.is_some(),
    }
}

/// The registries the provider pulls from: the `podman` section's on
/// a provider that uses podman, none on one that does not. See
/// [`capabilities`].
pub fn registries(config: &Config) -> &[String] {
    if config.podman_in_use() { &config.podman.registries } else { &[] }
}
