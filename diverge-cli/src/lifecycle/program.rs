//! Which program: the civilization, the provider, or the viewer.

use std::path::{Path, PathBuf};

/// One of the three programs the CLI starts and stops on its root. Each
/// is its own binary beside this one, holds its own lock file in the
/// root for as long as it runs, and is given its own log file there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Program {
    /// The civilization, `diverge-civilization`.
    Civilization,
    /// The provider, `diverge-provider`.
    Provider,
    /// The viewer, `diverge-viewer`, the desktop app.
    Viewer,
}

impl Program {
    /// The binary's file name: `diverge-civilization` or `diverge-provider`,
    /// with the host's executable suffix — `.exe` on Windows, nothing
    /// elsewhere.
    pub fn binary(self) -> String {
        let name = match self {
            Program::Civilization => "diverge-civilization",
            Program::Provider => "diverge-provider",
            Program::Viewer => "diverge-viewer",
        };
        format!("{name}{}", std::env::consts::EXE_SUFFIX)
    }

    /// The lock file the program holds in `root` for its life, named
    /// as the SDK names it for the program —
    /// [`civilization::LOCK_FILE`](diverge_sdk::civilization::LOCK_FILE) or
    /// [`provider::LOCK_FILE`](diverge_sdk::provider::LOCK_FILE) — so
    /// that the CLI finds it where the program does.
    pub fn lock(self, root: &Path) -> PathBuf {
        match self {
            Program::Civilization => root.join(diverge_sdk::civilization::LOCK_FILE),
            Program::Provider => root.join(diverge_sdk::provider::LOCK_FILE),
            Program::Viewer => root.join(crate::config::VIEWER_LOCK_FILE),
        }
    }

    /// The file in `root` a started program's stdout and stderr go
    /// to: `civilization.log` or `provider.log`, truncated at every start.
    pub fn log(self, root: &Path) -> PathBuf {
        match self {
            Program::Civilization => root.join("civilization.log"),
            Program::Provider => root.join("provider.log"),
            Program::Viewer => root.join("viewer.log"),
        }
    }

    /// The program's name in a line printed or an error: `civilization` or
    /// `provider`.
    pub fn word(self) -> &'static str {
        match self {
            Program::Civilization => "civilization",
            Program::Provider => "provider",
            Program::Viewer => "viewer",
        }
    }
}
