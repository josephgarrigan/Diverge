//! The request a run is: the template and the record's mounts, a
//! lazy dependency's template and the agent's paths, or a
//! eager tool's template alone, as the provider protocol states a
//! container.

use diverge_sdk::daemon::endpoints::agents::create::client::request::VolumeMount;
use diverge_sdk::daemon::endpoints::agents::create::client::request::Image as TemplateImage;
use diverge_sdk::daemon::key;
use diverge_sdk::daemon::template::Template;
use diverge_sdk::shared::containers::dependencies;
use diverge_sdk::shared::containers::request;

use super::fuse::Mounts;

/// The container to run: the template's image and arguments, the
/// `limits` — its memory and its disk, as
/// [`images::limits`](super::images::limits) sums what the image
/// needs and what the template adds — with the template's id and the
/// record's `index` among the records made from it, which
/// the container is told at its registration; the volumes of the provider in effect as the template and the record name
/// them — a mount states which mode it means the volume to have,
/// which the provider holds the volume to, refusing the run for one
/// in another mode; and every FUSE mount under the id the daemon
/// serves it by.
pub async fn container<T>(template_id: &str, index: u64, template: &Template<T>, (memory, disk): (u64, u64), volumes: &[VolumeMount], mounts: &Mounts) -> request::Container {
    let (fuse_file_mounts, fuse_directory_mounts) = mounts.lists().await;
    request::Container {
        image: image(&template.image),
        template: template_id.to_string(),
        which: request::Which::Index(index),
        memory,
        disk,
        volume_mounts: volume_mounts(volumes),
        fuse_file_mounts,
        fuse_directory_mounts,
        arguments: template.arguments.clone(),
    }
}

/// The container a tool is: its template's image and
/// arguments, the `limits`, with the template's id and the tool's
/// `owner`, which the container is told at its registration; the
/// volumes of the provider its template names, where it names one;
/// and every FUSE mount — of providers' volumes, and of its agent's
/// paths — under the id the daemon serves it by. A tool whose
/// template names none of them has none: `mounts` is then empty.
pub async fn tool_container(template_id: &str, owner: key::Owner, template: &dependencies::Template, (memory, disk): (u64, u64), mounts: &Mounts) -> request::Container {
    let (fuse_file_mounts, fuse_directory_mounts) = mounts.lists().await;
    let volumes = template.provider.as_ref().map(|provider| provider.volume_mounts.as_slice()).unwrap_or(&[]);
    request::Container {
        image: template.image.clone(),
        template: template_id.to_string(),
        which: request::Which::Owner(owner),
        memory,
        disk,
        volume_mounts: volume_mounts(volumes),
        fuse_file_mounts,
        fuse_directory_mounts,
        arguments: template.arguments.clone(),
    }
}

/// Volume mounts as a run names them: member for member, the mode a
/// mount means its volume to have under the run's own name for it.
fn volume_mounts(volumes: &[VolumeMount]) -> Vec<request::VolumeMount> {
    volumes
        .iter()
        .map(|mount| request::VolumeMount {
            volume_name: mount.volume_name.clone(),
            volume_relative_path: mount.volume_relative_path.clone(),
            mode: mount.volume_mode,
            overlay_disk: mount.overlay_disk,
            container_path: mount.container_path.clone(),
        })
        .collect()
}

/// A template's image as a run names it: the digest and every
/// reference, which the chooser judges a provider by before the
/// container is built — see
/// [`capable::registry`](super::capable::registry).
pub fn image(image: &TemplateImage) -> request::Image {
    request::Image {
        digest: image.digest.clone(),
        references: image
            .references
            .iter()
            .map(|reference| request::Reference {
                registry: reference.registry.clone(),
                name: reference.name.clone(),
            })
            .collect(),
    }
}
