//! Reading the file, and resolving what it names.

use std::io;
use std::path::{Path, PathBuf};

use super::Config;
use super::Error;

/// The name the file has, and the only one looked for.
const FILE: &str = "provider.yaml";

/// The members a document may hold that this provider has none of:
/// what an earlier provider was told about the civilizations connected
/// to it — the messages it relayed between them, whether they were
/// listed, whether it relayed their connections to each other — and
/// about the volumes it kept. The rules:
///
/// 1. **A document may hold any of the four.** An earlier provider
///    wrote the first three whenever it wrote the document, set or
///    not, and `volumes` where it kept any.
/// 2. **Read past, at the top of the document only.** [`load`] takes
///    the four out before the document is read, so a provider
///    whose document names them starts. Every other key the
///    document does not have is refused, as ever, and so is one of
///    these names anywhere but the top.
/// 3. **Gone at the next write.** Nothing writes them: a document
///    written again by any setting's change no longer holds them.
/// 4. **The same for every reader.** Whatever else reads the
///    document as this type — the CLI, for a setting — takes the
///    same four out the same way, by this list.
pub const RETIRED: [&str; 4] = ["messages", "discovery", "connections", "volumes"];

/// The configuration at `root`: `provider.yaml` read and parsed, or
/// the defaults where there is no such file, with every path in it
/// resolved against `root` — `podman.storage_path`
/// and `images.path` — so
/// that what comes back holds every path absolute. A file that does
/// not parse, or names a key the document does not have, is
/// [`Error::Parse`], with the path to the value that was wrong —
/// but for the four members [`RETIRED`] names, which are read past.
/// Nothing on disk is made or checked here: that is the provider's,
/// at its start.
pub async fn load(root: &Path) -> Result<Config, Error> {
    let file = root.join(FILE);
    let mut config: Config = match tokio::fs::read(&file).await {
        Ok(bytes) => {
            let mut document: serde_yaml_ng::Value = serde_path_to_error::deserialize(serde_yaml_ng::Deserializer::from_slice(&bytes))
                .map_err(|source| Error::Parse { path: file.clone(), source })?;
            if let serde_yaml_ng::Value::Mapping(members) = &mut document {
                for retired in RETIRED {
                    members.remove(retired);
                }
            }
            serde_path_to_error::deserialize(document).map_err(|source| Error::Parse { path: file, source })?
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Config::default(),
        Err(source) => return Err(Error::Io { path: file, source }),
    };
    config.podman.storage_path = resolve(root, &config.podman.storage_path);
    if let Some(images) = &mut config.images {
        images.path = resolve(root, &images.path);
    }
    Ok(config)
}

/// A path of the document as the provider takes it: a relative one
/// joined onto `root`, the directory that holds `provider.yaml`; an
/// absolute one as written. What [`load`] does to every path, and
/// what anything that reads a path out of the document unloaded —
/// the CLI, before it moves podman's data — does to it, so that both
/// mean the same directory.
pub fn resolve(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() { path.to_path_buf() } else { root.join(path) }
}
