//! What a container's provider and mounts come to: its template's, and
//! its own beside them.

use diverge_sdk::daemon::agent_log::Identity;
use diverge_sdk::daemon::endpoints::agents::create::client::request::{FuseMount, VolumeMount};
use diverge_sdk::daemon::reference;
use diverge_sdk::daemon::template::Template;
use diverge_sdk::shared::containers::dependencies;

use crate::store::agents::Agent;

/// The provider and the mounts in effect for an agent or a tool:
/// what its container is started with, and what the record is
/// said to mount. The one place the template's and the record's own
/// are put together; every reader of either goes through it. The
/// rules:
///
/// 1. **The provider** is the template's where the template names one;
///    else the record's own; else none, and the daemon chooses one at
///    each start.
/// 2. **The volume mounts** are the template's provider's, in order,
///    and the record's own after them. They are the provider in
///    effect's volumes, all of them.
/// 3. **The FUSE mounts** are the template's, in order, and the
///    record's own after them, the files and the directories each.
/// 4. **Nothing is dropped.** A record's own provider beside a
///    template's is refused at its create and at its edit, so rule 1
///    never discards one that was accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effective {
    /// The provider, by rule 1.
    pub provider: Option<Identity>,
    /// The volume mounts, by rule 2.
    pub volume_mounts: Vec<VolumeMount>,
    /// The files mounted over FUSE, by rule 3.
    pub fuse_file_mounts: Vec<FuseMount>,
    /// The directories mounted over FUSE, by rule 3.
    pub fuse_directory_mounts: Vec<FuseMount>,
}

impl Effective {
    /// What is in effect for a template and a record's own four.
    pub fn of<Type>(
        template: &Template<Type>,
        provider: Option<&Identity>,
        volume_mounts: &[VolumeMount],
        fuse_file_mounts: &[FuseMount],
        fuse_directory_mounts: &[FuseMount],
    ) -> Effective {
        let pinned = template.provider.as_ref();
        Effective {
            provider: pinned.map(|pinned| &pinned.identity).or(provider).cloned(),
            volume_mounts: pinned.iter().flat_map(|pinned| &pinned.volume_mounts).chain(volume_mounts).cloned().collect(),
            fuse_file_mounts: template.fuse_file_mounts.iter().chain(fuse_file_mounts).cloned().collect(),
            fuse_directory_mounts: template.fuse_directory_mounts.iter().chain(fuse_directory_mounts).cloned().collect(),
        }
    }

    /// What is in effect for a tool: its template's own
    /// provider and volume mounts, whole, since no record of one adds
    /// anything beside its template. The agent's paths it mounts are
    /// no volume's and are not here.
    pub fn of_dependency(template: &dependencies::Template) -> Effective {
        let pinned = template.provider.as_ref();
        Effective {
            provider: pinned.map(|pinned| pinned.identity.clone()),
            volume_mounts: pinned.map(|pinned| pinned.volume_mounts.clone()).unwrap_or_default(),
            fuse_file_mounts: template.fuse_file_mounts.clone(),
            fuse_directory_mounts: template.fuse_directory_mounts.clone(),
        }
    }

    /// What is in effect for an agent, given its template.
    pub fn of_agent<Type>(template: &Template<Type>, agent: &Agent) -> Effective {
        Effective::of(template, agent.provider.as_ref(), &agent.volume_mounts, &agent.fuse_file_mounts, &agent.fuse_directory_mounts)
    }

    /// Every volume of this daemon's these mounts name: the provider
    /// in effect's volume mounts, and the volume of each FUSE mount,
    /// each once. A FUSE mount of a volume on another daemon names
    /// none: that volume is the other daemon's, and a provider and a
    /// name there are no volume here, whatever they spell.
    pub fn volumes(&self) -> Vec<reference::Volume> {
        let mut named = Vec::new();
        if let Some(provider) = &self.provider {
            for mount in &self.volume_mounts {
                named.push(reference::Volume {
                    provider: provider.clone(),
                    name: mount.volume_name.clone(),
                });
            }
        }
        for mount in self.fuse_file_mounts.iter().chain(&self.fuse_directory_mounts).filter(|mount| mount.daemon.is_none()) {
            named.push(reference::Volume {
                provider: mount.provider.clone(),
                name: mount.volume_name.clone(),
            });
        }
        named.sort_by(|a, b| (format!("{:?}", a.provider), &a.name).cmp(&(format!("{:?}", b.provider), &b.name)));
        named.dedup();
        named
    }
}
