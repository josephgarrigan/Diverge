//! A host path, as podman is told it.

use std::path::Path;

/// A host path as the tool and podman see it: on Linux, the path
/// itself.
#[cfg(target_os = "linux")]
pub fn tool_path(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// A host path as the tool and podman see it: the machine's view of
/// it.
#[cfg(not(target_os = "linux"))]
pub fn tool_path(path: &Path) -> String {
    crate::host::tools::podman::path(path)
}
