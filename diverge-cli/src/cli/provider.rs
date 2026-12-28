//! One setting of the provider's document, read or written by itself:
//! its port, its identity, whom it accepts, whom it dials, the
//! registries it pulls from, where podman keeps its data, how much
//! its image cache may hold, whether it runs containers, its image Store,
//! and where it serves what is exposed. Every one keeps the rules of
//! [`setting`](super::setting). They are the only way the CLI works
//! on `provider.yaml`: there is no `provider config`.

use std::path::{Path, PathBuf};

use diverge_provider::config::Config;
use diverge_provider::config::containers;
use diverge_provider::config::expose as expose_section;
use diverge_provider::config::images as images_section;
use diverge_provider::config::outgoing;
use diverge_provider::host::expose as exposing;
use diverge_provider::host::relocate;
use diverge_sdk::shared;

use super::Error;
use super::setting::{add, delete, hold, identities, line, number, read, set, write};
use crate::arguments::{Bytes, Containers, Expose, ExposePort, ExposeUrl, Identity, ImageCacheDisk, Images, ImagesCapacity, ImagesPath, Incoming, Logging, Outgoing, Podman, Port, Registries, StoragePath, Switch};
use crate::document::{self, Which};
use crate::lifecycle::Program;

/// `diverge provider port get|set`.
pub async fn port(root: &Path, action: Port) -> Result<(), Error> {
    match action {
        Port::Get => number(read::<Config>(root, Which::Provider).await?.port.into()).await,
        Port::Set { value } => {
            provider(root, |config| {
                config.port = value;
                Ok(())
            })
            .await
        }
    }
}

/// `diverge provider identity get|set`, by the rules of the civilization's
/// [`identity`](super::setting::identity): a `get` prints
/// `{"issuer":"…","subject":"…"}` or `null`; a `set` takes both the
/// issuer and the subject, writes the identity whole, and never makes
/// it absent.
pub async fn identity(root: &Path, action: Identity) -> Result<(), Error> {
    match action {
        Identity::Get => line(&read::<Config>(root, Which::Provider).await?.identity).await,
        Identity::Set { issuer, subject } => {
            provider(root, |config| {
                config.identity = Some(shared::Identity { issuer, subject });
                Ok(())
            })
            .await
        }
    }
}

/// `diverge provider incoming get|add|delete`: the list of identities
/// the provider accepts, `incoming`, as the civilization's `admins` is
/// worked on.
pub async fn incoming(root: &Path, action: Incoming) -> Result<(), Error> {
    match action {
        Incoming::Get => identities(&read::<Config>(root, Which::Provider).await?.incoming).await,
        Incoming::Add { issuer, subject } => {
            provider(root, |config| add("incoming", &mut config.incoming, shared::Identity { issuer, subject })).await
        }
        Incoming::Delete { index } => provider(root, |config| delete("incoming", &mut config.incoming, index)).await,
    }
}

/// `diverge provider outgoing get|add|delete`: the list of peers the
/// provider dials, `outgoing`, by these rules:
///
/// - A `get` prints every peer, one JSON line each, in the document's
///   order: `{"index":0,"address":"…","issuer":"…","subject":"…"}`,
///   the identity's two members beside the address and not beneath a
///   member of their own, as an `add` takes them.
/// - An `add` takes the address and the identity's issuer and
///   subject, all three, and puts the peer after the last. A peer the
///   list already has — the same address and the same identity — is
///   refused; the same identity at another address, or another
///   identity at the same address, is another peer.
/// - A `delete` takes the index.
pub async fn outgoing(root: &Path, action: Outgoing) -> Result<(), Error> {
    match action {
        Outgoing::Get => {
            let config = read::<Config>(root, Which::Provider).await?;
            let mut text = Vec::new();
            for (index, peer) in config.outgoing.iter().enumerate() {
                let line = serde_json::json!({
                    "index": index,
                    "address": peer.address,
                    "issuer": peer.identity.issuer,
                    "subject": peer.identity.subject,
                });
                serde_json::to_writer(&mut text, &line).map_err(document::Error::Json)?;
                text.push(b'\n');
            }
            write(text).await
        }
        Outgoing::Add { address, issuer, subject } => {
            provider(root, |config| {
                let identity = shared::Identity { issuer, subject };
                match config.outgoing.iter().position(|peer| peer.address == address && peer.identity == identity) {
                    Some(index) => {
                        Err(Error::Listed { list: "outgoing", item: format!("{identity}, at `{address}`,"), index })
                    }
                    None => {
                        config.outgoing.push(outgoing::Outgoing { address, identity });
                        Ok(())
                    }
                }
            })
            .await
        }
        Outgoing::Delete { index } => provider(root, |config| delete("outgoing", &mut config.outgoing, index)).await,
    }
}

/// `diverge provider containers …`: whether the provider runs
/// containers, and the settings of that. The `containers` section of
/// the document is the provider running containers, and the section
/// absent is it running none; so, by these rules:
///
/// - `enabled` prints `true` where the section is there and `false`
///   where it is not. It is answered whether the provider is running
///   or not.
/// - `enable` makes the section, with its defaults, where it is
///   absent. Where it is there, nothing is changed and nothing is
///   written: its settings are kept, never put back to their
///   defaults.
/// - `disable` removes the section. Its settings go with it, since
///   they are the section's and the document has nowhere else to
///   keep them: an `enable` after is the defaults again.
/// - A setting's `get` prints the number, or `null` where the section
///   is absent: the default is not printed, since nothing is in
///   effect. A switch's `enabled` — `memory_usage`, `disk_usage` —
///   prints `true` or `false`, or `null` the same way.
/// - A setting's `set` is refused where the section is absent,
///   [`Error::Disabled`]: it never enables containers by the way,
///   since a provider that runs containers needs podman and the
///   container proxy at its next start.
/// - `enable`, `disable` and a `set` each hold the provider's lock
///   and are refused while it runs, as every write is.
pub async fn containers(root: &Path, action: Containers) -> Result<(), Error> {
    match action {
        Containers::Enabled => line(&read::<Config>(root, Which::Provider).await?.containers.is_some()).await,
        Containers::Enable => {
            provider(root, |config| {
                config.containers.get_or_insert_with(containers::Containers::default);
                Ok(())
            })
            .await
        }
        Containers::Disable => {
            provider(root, |config| {
                config.containers = None;
                Ok(())
            })
            .await
        }
        Containers::ContainerOverlayDisk(action) => {
            bytes(root, action, |section| &mut section.container_overlay_disk).await
        }
        Containers::Memory(action) => bytes(root, action, |section| &mut section.memory).await,
        Containers::MemoryUsage(action) => switch(root, action, |section| &mut section.memory_usage).await,
        Containers::DiskUsage(action) => switch(root, action, |section| &mut section.disk_usage).await,
    }
}

/// One setting of the `containers` section that is on or off, read or
/// written: `of` is the setting in the section. As [`bytes`] is: read
/// as `null` where the section is absent, and a write refused there.
async fn switch(root: &Path, action: Switch, of: impl FnOnce(&mut containers::Containers) -> &mut bool) -> Result<(), Error> {
    let to = match action {
        Switch::Enabled => {
            let mut config = read::<Config>(root, Which::Provider).await?;
            return line(&config.containers.as_mut().map(|section| *of(section))).await;
        }
        Switch::Enable => true,
        Switch::Disable => false,
    };
    provider(root, |config| match &mut config.containers {
        Some(section) => {
            *of(section) = to;
            Ok(())
        }
        None => Err(Error::Disabled { section: "containers", program: Program::Provider }),
    })
    .await
}

/// One setting of the `containers` section that is a number of
/// bytes, read or written: `of` is the setting in the section. See
/// [`containers`] for the rules.
async fn bytes(root: &Path, action: Bytes, of: impl FnOnce(&mut containers::Containers) -> &mut u64) -> Result<(), Error> {
    match action {
        Bytes::Get => {
            let mut config = read::<Config>(root, Which::Provider).await?;
            line(&config.containers.as_mut().map(|section| *of(section))).await
        }
        Bytes::Set { value } => {
            provider(root, |config| match &mut config.containers {
                Some(section) => {
                    *of(section) = value;
                    Ok(())
                }
                None => Err(Error::Disabled { section: "containers", program: Program::Provider }),
            })
            .await
        }
    }
}

/// What is wrong with an `expose` URL that ends with `/`.
const EXPOSE_SLASH: &str = "the URL ends with `/`, which an expose URL does not: write it without the trailing slash";

/// What is wrong with any other `expose` URL the provider does not
/// take.
const EXPOSE_URL: &str = "the URL is not an http or https URL with a host and with no user, query or fragment";

/// What is wrong with an `expose` port that is the provider's own.
const EXPOSE_PORT: &str = "the port is the provider's own port, which exposures are not served on";

/// `diverge provider expose …`: whether the provider serves, to the
/// public, what the identities connected to it expose, and where. The
/// `expose` section is the provider serving exposures, as `containers`
/// is it running containers, by the same rules:
///
/// - `enabled` prints `true` where the section is there.
/// - `enable` makes the section with its defaults, the URL
///   `http://localhost` and the port `80`, where it is absent; where
///   it is there nothing is changed or written.
/// - `disable` removes the section, and the URL and the port with it.
/// - `url get` and `port get` each print the setting, or `null` where
///   the section is absent.
/// - `url set` and `port set` each write the setting, and are refused
///   where the section is absent, [`Error::Disabled`].
/// - A URL a `set` writes is one [`exposing::address`] reads — which
///   refuses one that ends with `/`, naming that — and a
///   port one is not the provider's own `port`: what the provider
///   checks at its start is checked before it is written, and one
///   that fails is refused, [`Error::Value`]. An `enable` writes the
///   defaults unchecked, and a later `port set` of the provider's own
///   port is not checked against the expose port: the provider
///   refuses to start on the two being one.
/// - `enable`, `disable` and a `set` each hold the provider's lock
///   and are refused while it runs.
pub async fn expose(root: &Path, action: Expose) -> Result<(), Error> {
    match action {
        Expose::Enabled => line(&read::<Config>(root, Which::Provider).await?.expose.is_some()).await,
        Expose::Enable => {
            provider(root, |config| {
                config.expose.get_or_insert_with(expose_section::Expose::default);
                Ok(())
            })
            .await
        }
        Expose::Disable => {
            provider(root, |config| {
                config.expose = None;
                Ok(())
            })
            .await
        }
        Expose::Url(ExposeUrl::Get) => line(&read::<Config>(root, Which::Provider).await?.expose.map(|section| section.url)).await,
        Expose::Url(ExposeUrl::Set { value }) => {
            provider(root, |config| {
                let own = config.port;
                match &mut config.expose {
                    Some(section) => {
                        exposed(own, &value, section.port)?;
                        section.url = value;
                        Ok(())
                    }
                    None => Err(Error::Disabled { section: "expose", program: Program::Provider }),
                }
            })
            .await
        }
        Expose::Port(ExposePort::Get) => line(&read::<Config>(root, Which::Provider).await?.expose.map(|section| section.port)).await,
        Expose::Port(ExposePort::Set { value }) => {
            provider(root, |config| {
                let own = config.port;
                match &mut config.expose {
                    Some(section) => {
                        exposed(own, &section.url, value)?;
                        section.port = value;
                        Ok(())
                    }
                    None => Err(Error::Disabled { section: "expose", program: Program::Provider }),
                }
            })
            .await
        }
    }
}

/// Whether `url` and `port` are an `expose` section the provider
/// whose own port is `own` starts with: see [`expose`].
fn exposed(own: u16, url: &str, port: u16) -> Result<(), Error> {
    match exposing::address(url) {
        Ok(_) => {}
        Err(exposing::Refused::Slash) => return Err(Error::Value(EXPOSE_SLASH)),
        Err(exposing::Refused::Form) => return Err(Error::Value(EXPOSE_URL)),
    }
    if port == own {
        return Err(Error::Value(EXPOSE_PORT));
    }
    Ok(())
}

/// `diverge provider images …`: whether the provider keeps a Store,
/// where, and how much it may hold. The `images` section is the
/// provider keeping one, as `containers` is it running containers;
/// its path is a folder, worked on as podman's storage path is; and
/// its capacity is held to what the Store holds. By these rules:
///
/// - `enabled` prints `true` where the section is there.
/// - `enable` makes the section, with its defaults — the path
///   `provider/images`, a capacity of 32 GiB — where it is absent.
///   Where it is there, nothing is changed and nothing is written:
///   its settings are kept, never put back to their defaults.
///   Nothing on disk is made: the provider makes the folder at its
///   start.
/// - `disable` removes the section. The folder and what is in it are
///   left: a later `enable` with the same path finds the Store as it
///   was.
/// - `path get` prints the path resolved, or `null` where the
///   section is absent.
/// - `path set` moves the Store before it writes the path — see
///   [`relocate::folder`] — by a rename where one filesystem holds
///   both paths and by a checked copy, its source deleted only once
///   the path is written, where two do; all or nothing, and taken up
///   again where it was cut short. With `--no-transfer` the path is
///   written and nothing is moved or deleted.
/// - `path delete` deletes the Store's folder and every image in it,
///   and writes nothing: the section and its path stay, and the
///   provider makes an empty Store there at its next start.
/// - `capacity get` prints the number, or `null` where the section
///   is absent. `capacity set` is refused where the number is less
///   than what the images clients own take, [`Error::Capacity`]: a
///   Store evicts nothing that is owned, so it would start over its
///   capacity. What is only cached does not count: the provider
///   removes it whenever room is needed.
/// - `capacity_used` prints the capacity, `used` — the bytes the
///   owned images take, each blob counted once — `cached` — the
///   bytes kept besides — and `free`, the capacity less `used`; or
///   `null` where the section is absent. Read from the Store's
///   folder as the provider reads it.
/// - A setting's `set`, and `path delete`, are refused where the
///   section is absent, [`Error::Disabled`]. Every write holds the
///   provider's lock from its first step to its last.
pub async fn images(root: &Path, action: Images) -> Result<(), Error> {
    let absent = || Error::Disabled { section: "images", program: Program::Provider };
    let place = |path: &Path| absolute(&diverge_provider::config::resolve(root, path));
    let given = |path: PathBuf| if path.is_absolute() { absolute(&path) } else { Ok(path) };
    match action {
        Images::Enabled => line(&read::<Config>(root, Which::Provider).await?.images.is_some()).await,
        Images::Enable => {
            provider(root, |config| {
                config.images.get_or_insert_with(images_section::Images::default);
                Ok(())
            })
            .await
        }
        Images::Disable => {
            provider(root, |config| {
                config.images = None;
                Ok(())
            })
            .await
        }
        Images::Path(ImagesPath::Get) => {
            let config = read::<Config>(root, Which::Provider).await?;
            match &config.images {
                Some(section) => write(format!("{}\n", place(&section.path)?.display()).into_bytes()).await,
                None => line(&serde_json::Value::Null).await,
            }
        }
        Images::Path(ImagesPath::Set { path, no_transfer }) => {
            let held = hold(root, Program::Provider).await?;
            let mut config = read::<Config>(root, Which::Provider).await?;
            let old = place(&config.images.as_ref().ok_or_else(absent)?.path)?;
            let written = given(path)?;
            let new = place(&written)?;
            let carried = if old == new || no_transfer {
                None
            } else {
                Some(relocate::folder(&old, &new).await.map_err(Error::Relocate)?)
            };
            config.images.as_mut().ok_or_else(absent)?.path = written;
            let stored = match serde_yaml_ng::to_string(&config) {
                Ok(yaml) => document::write(root, Which::Provider, &yaml).await,
                Err(error) => Err(document::Error::Serialize(error)),
            };
            if let Err(error) = stored {
                if let Some(carried) = carried {
                    carried.undo().await;
                }
                return Err(error.into());
            }
            if let Some(carried) = carried {
                carried.finish().await.map_err(Error::Leftover)?;
            }
            drop(held);
            Ok(())
        }
        Images::Path(ImagesPath::Delete) => {
            let held = hold(root, Program::Provider).await?;
            let config = read::<Config>(root, Which::Provider).await?;
            let folder = place(&config.images.as_ref().ok_or_else(absent)?.path)?;
            relocate::remove(&folder).await.map_err(Error::Wipe)?;
            drop(held);
            Ok(())
        }
        Images::Capacity(ImagesCapacity::Get) => {
            line(&read::<Config>(root, Which::Provider).await?.images.map(|section| section.capacity)).await
        }
        Images::Capacity(ImagesCapacity::Set { value }) => {
            let held = hold(root, Program::Provider).await?;
            let mut config = read::<Config>(root, Which::Provider).await?;
            let folder = place(&config.images.as_ref().ok_or_else(absent)?.path)?;
            let (used, _) = kept(&folder).await?;
            if value < used {
                return Err(Error::Capacity { holder: "the images clients own in the Store take".to_string(), capacity: value, used });
            }
            config.images.as_mut().ok_or_else(absent)?.capacity = value;
            let yaml = serde_yaml_ng::to_string(&config).map_err(document::Error::Serialize)?;
            document::write(root, Which::Provider, &yaml).await?;
            drop(held);
            Ok(())
        }
        Images::CapacityUsed => {
            let config = read::<Config>(root, Which::Provider).await?;
            let Some(section) = &config.images else {
                return line(&serde_json::Value::Null).await;
            };
            let (used, cached) = kept(&place(&section.path)?).await?;
            line(&serde_json::json!({
                "capacity": section.capacity,
                "used": used,
                "cached": cached,
                "free": section.capacity.saturating_sub(used),
            }))
            .await
        }
    }
}

/// What the Store in `folder` holds, in bytes: what the images
/// clients own take, and what is kept besides. Asked of the
/// provider's own [`Store`](diverge_provider::host::image_manager::Store),
/// opened on the folder with no provider running: every blob once,
/// and of those the ones an ownership record reaches. A folder that
/// is not there holds nothing.
async fn kept(folder: &Path) -> Result<(u64, u64), Error> {
    use diverge_provider::host::image_manager::Store;
    // A capacity that nothing passes, so that the room left says what
    // is owned by what it lacks.
    let store = Store::new(&images_section::Images { path: folder.to_path_buf(), capacity: u64::MAX });
    let every = store.used().await.map_err(|error| Error::Measure(error.to_string()))?;
    let room = store.room().await.map_err(|error| Error::Measure(error.to_string()))?;
    let owned = u64::MAX - room;
    Ok((owned, every.saturating_sub(owned)))
}

/// `diverge provider podman …`: the settings of the `podman` section,
/// each named as the section names it.
pub async fn podman(root: &Path, action: Podman) -> Result<(), Error> {
    match action {
        Podman::Registries(action) => registries(root, action).await,
        Podman::StoragePath(action) => storage_path(root, action).await,
        Podman::ImageCacheDisk(action) => image_cache_disk(root, action).await,
    }
}

/// `diverge provider podman registries get|add|delete`: the list of
/// registries the provider pulls from, `podman.registries`, by these
/// rules:
///
/// - A `get` prints every registry, one JSON line each, in the
///   document's order: `{"index":0,"host":"docker.io"}`. A document
///   with no `podman` section, or none of its `registries`, has the
///   default three, and those are what is printed.
/// - An `add` takes the host and puts it after the last, and refuses
///   one listed already. The host is written as given: that it is a
///   host, with no scheme and no path, is not asked here.
/// - A `delete` takes the index. Deleting the last registry leaves
///   the list empty, which is written as empty and is not the default
///   three.
/// - The list is read by a provider that uses podman, one with a
///   `containers` or an `images` section, and by no other; it is
///   written here either way.
async fn registries(root: &Path, action: Registries) -> Result<(), Error> {
    match action {
        Registries::Get => {
            let config = read::<Config>(root, Which::Provider).await?;
            let mut text = Vec::new();
            for (index, host) in config.podman.registries.iter().enumerate() {
                let line = serde_json::json!({"index": index, "host": host});
                serde_json::to_writer(&mut text, &line).map_err(document::Error::Json)?;
                text.push(b'\n');
            }
            write(text).await
        }
        Registries::Add { host } => {
            provider(root, |config| add("podman.registries", &mut config.podman.registries, host)).await
        }
        Registries::Delete { index } => {
            provider(root, |config| delete("podman.registries", &mut config.podman.registries, index)).await
        }
    }
}

/// `diverge provider podman image_cache_disk get|set`: the most
/// podman's image cache may hold, `podman.image_cache_disk`, in
/// bytes. A `get` prints the number the provider runs with, the
/// default where the document has none. A `set` writes it as given:
/// nothing in the cache is removed here, and a cache already over a
/// smaller number is trimmed by the provider at its next deploy, as
/// it trims at every one. The number is read by a provider that uses
/// podman, and written here either way.
async fn image_cache_disk(root: &Path, action: ImageCacheDisk) -> Result<(), Error> {
    match action {
        ImageCacheDisk::Get => number(read::<Config>(root, Which::Provider).await?.podman.image_cache_disk).await,
        ImageCacheDisk::Set { value } => {
            provider(root, |config| {
                config.podman.image_cache_disk = value;
                Ok(())
            })
            .await
        }
    }
}

/// `diverge provider podman storage_path get|set|delete`: where podman
/// keeps its data, `podman.storage_path`, by these rules:
///
/// - A `get` prints the path as the provider takes it: absolute, a
///   relative one joined onto the root. One line, the path as it is
///   and not as JSON.
/// - A `set` holds the provider's lock from its first step to its
///   last — see [`hold`] — so it is refused while the provider runs,
///   and the provider cannot start while podman's data is between two
///   places.
/// - The path is written as it was given where it is relative, and
///   made absolute and plain where it is absolute. The old path and
///   the new are compared resolved; the same one is written and
///   nothing is moved.
/// - Without `--no-transfer`, podman's data is carried from the old
///   path to the new before anything is written — see
///   [`relocate`] for how, on each host. If it cannot be, nothing is
///   left moved and the path is not written: [`Error::Relocate`].
///   A provider that uses no podman — neither a `containers` section
///   nor an `images` section — keeps nothing there, and nothing is
///   carried.
/// - Then the path is written. If the write fails, the data is
///   carried back.
/// - Then the transfer is let go of: where the two paths are on
///   different filesystems the data was copied, and the old copy is
///   deleted only now. A copy that will not be deleted is
///   [`Error::Leftover`], with the data at the new path and the path
///   written.
/// - With `--no-transfer` nothing is moved or deleted. On Windows it
///   is refused while podman still holds the old path's machine: the
///   provider would refuse to start beside it.
/// - A `delete` holds the provider's lock as a `set` does, and then
///   deletes everything podman keeps at the path and everything
///   outside it that names it — see [`relocate::wipe`] — so that the
///   provider starts on the path as on one never used. The path is
///   not changed, and a provider that uses no podman has its folder
///   deleted all the same, if it has one. It is how a path is changed
///   with nothing carried on Windows: the old path's data deleted
///   first, then a `set --no-transfer`.
/// - Nothing is printed.
async fn storage_path(root: &Path, action: StoragePath) -> Result<(), Error> {
    match action {
        StoragePath::Get => {
            let config = read::<Config>(root, Which::Provider).await?;
            let path = absolute(&diverge_provider::config::resolve(root, &config.podman.storage_path))?;
            write(format!("{}\n", path.display()).into_bytes()).await
        }
        StoragePath::Set { path, no_transfer } => {
            let held = hold(root, Program::Provider).await?;
            let mut config = read::<Config>(root, Which::Provider).await?;
            let old = absolute(&diverge_provider::config::resolve(root, &config.podman.storage_path))?;
            let written = if path.is_absolute() { absolute(&path)? } else { path };
            let new = absolute(&diverge_provider::config::resolve(root, &written))?;
            let carried = if old == new || !config.podman_in_use() {
                None
            } else if no_transfer {
                #[cfg(windows)]
                relocate::machine::blocked(&old).await.map_err(Error::Relocate)?;
                None
            } else {
                Some(relocate::transfer(&old, &new).await.map_err(Error::Relocate)?)
            };
            config.podman.storage_path = written;
            let stored = match serde_yaml_ng::to_string(&config) {
                Ok(yaml) => document::write(root, Which::Provider, &yaml).await,
                Err(error) => Err(document::Error::Serialize(error)),
            };
            if let Err(error) = stored {
                if let Some(carried) = carried {
                    carried.undo().await;
                }
                return Err(error.into());
            }
            if let Some(carried) = carried {
                carried.finish().await.map_err(Error::Leftover)?;
            }
            drop(held);
            Ok(())
        }
        StoragePath::Delete => {
            let held = hold(root, Program::Provider).await?;
            let config = read::<Config>(root, Which::Provider).await?;
            let path = absolute(&diverge_provider::config::resolve(root, &config.podman.storage_path))?;
            relocate::wipe(&path).await.map_err(Error::Wipe)?;
            drop(held);
            Ok(())
        }
    }
}

/// `path` made absolute and plain, without asking the filesystem:
/// against the working directory where it is relative, its `.` and
/// separators put right.
fn absolute(path: &Path) -> Result<PathBuf, Error> {
    std::path::absolute(path).map_err(Error::Path)
}

/// A write to the provider's document: see
/// [`set`](super::setting::set).
async fn provider(root: &Path, change: impl FnOnce(&mut Config) -> Result<(), Error>) -> Result<(), Error> {
    set(root, Program::Provider, Which::Provider, change).await
}

/// `provider logging enabled|enable|disable`: the one boolean, read as
/// it is in effect — `true` where it was never written — and written
/// whole. `enable` and `disable` hold the provider's lock and are
/// refused while it runs.
pub async fn logging(root: &Path, action: Logging) -> Result<(), Error> {
    match action {
        Logging::Enabled => line(&read::<Config>(root, Which::Provider).await?.logging).await,
        Logging::Enable => {
            provider(root, |config| {
                config.logging = true;
                Ok(())
            })
            .await
        }
        Logging::Disable => {
            provider(root, |config| {
                config.logging = false;
                Ok(())
            })
            .await
        }
    }
}
