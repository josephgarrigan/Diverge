//! Runtime installation and Postgres caching of Antigravity App and `agy` CLI.
//!
//! - `agy` CLI is pinned to release `1.6.0` with upstream SHA-512 checksums from
//!   `antigravity-cli-auto-updater`'s manifest.
//! - Antigravity desktop (`2.42.0`) is pinned by release URL and SHA-256
//!   (upstream `getting-started.md` publishes direct tarballs without an official
//!   checksum manifest, so checksums below are pinned from the verified upstream
//!   `2.42.0-6194469217894400` release artifacts).
//! - Both installers cache only successful installs so transient startup errors
//!   retry cleanly without restarting the container.

use std::future::Future;
use std::path::Path;

use futures_util::StreamExt as _;
use sha2::{Digest as _, Sha256};
use tokio::io::AsyncWriteExt as _;
use tokio::process::Command;
use tokio::sync::OnceCell;

use crate::{cache, caller};

pub const APP_DIR: &str = "/opt/antigravity";
pub const AGY_BIN: &str = "/root/.local/bin/agy";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PinnedArtifact {
    pub version: &'static str,
    pub url: &'static str,
    pub hash: &'static str,
}

const CLI_X64: PinnedArtifact = PinnedArtifact {
    version: "1.6.0",
    url: "https://storage.googleapis.com/antigravity-public/antigravity-cli/1.6.0-6289397793030144/linux-x64/cli_linux_x64.tar.gz",
    hash: "213ec4765c6d34a570a65755ab67ffb3f64888be7481e2359873aaaa828a99bda23e8b982375a560d05026b52fa12a4750e791b129b78659a35a4fc0669ca843",
};

const CLI_ARM64: PinnedArtifact = PinnedArtifact {
    version: "1.6.0",
    url: "https://storage.googleapis.com/antigravity-public/antigravity-cli/1.6.0-6289397793030144/linux-arm/cli_linux_arm64.tar.gz",
    hash: "ca6f71b519e4d00c010dc15895c49eddf51cd7701cd2a8c2629b2fa29d5e5f383600988d18f240531cf4318561315e2f133e51cb92d6e7b28043a152de8a4564",
};

const APP_X64: PinnedArtifact = PinnedArtifact {
    version: "2.42.0",
    url: "https://storage.googleapis.com/antigravity-public/antigravity-hub/2.42.0-6194469217894400/linux-x64/Antigravity.tar.gz",
    hash: "3d676365baf5620584ddd81e14f25b62d6886f8dd75305ec06d2827cbf8987b2",
};

const APP_ARM64: PinnedArtifact = PinnedArtifact {
    version: "2.42.0",
    url: "https://storage.googleapis.com/antigravity-public/antigravity-hub/2.42.0-6194469217894400/linux-arm/Antigravity.tar.gz",
    hash: "0c1208bbbdaec55b5df080f0964d0ad9175d13e3d70def82fe4858d549d89175",
};

const ARCHIVE_PATH: &str = "/tmp/antigravity.tar.gz";

#[derive(Debug, Clone, Copy)]
pub enum Source {
    Cached,
    Downloaded,
    Preinstalled,
}

impl Source {
    pub const fn phrase(self) -> &'static str {
        match self {
            Source::Cached => "from database cache",
            Source::Downloaded => "downloaded",
            Source::Preinstalled => "preinstalled",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Installed {
    pub version: String,
    pub binary: String,
    pub source: Source,
}

static INSTALLED: OnceCell<Installed> = OnceCell::const_new();
static CLI_INSTALLED: OnceCell<()> = OnceCell::const_new();

pub async fn installed() -> Result<&'static Installed, String> {
    retry_once(&INSTALLED, ensure_installed).await
}

async fn retry_once<T, F, Fut>(cell: &OnceCell<T>, init: F) -> Result<&T, String>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<T, String>>,
{
    cell.get_or_try_init(init).await
}

pub fn platform_key() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" => "linux-arm",
        _ => "linux-x64",
    }
}

pub fn pinned_cli() -> &'static PinnedArtifact {
    match std::env::consts::ARCH {
        "aarch64" => &CLI_ARM64,
        _ => &CLI_X64,
    }
}

pub fn pinned_app(platform: &str) -> &'static PinnedArtifact {
    match platform {
        "linux-arm" => &APP_ARM64,
        _ => &APP_X64,
    }
}

async fn ensure_installed() -> Result<Installed, String> {
    retry_once(&CLI_INSTALLED, install_cli).await?;

    let platform = platform_key();
    let app = pinned_app(platform);

    if let Some(bin) = find_app_binary().await {
        return Ok(Installed {
            version: app.version.to_string(),
            binary: bin,
            source: Source::Preinstalled,
        });
    }

    let cached = if caller::by_hand() {
        None
    } else {
        cache::reach(platform).await.ok().flatten()
    };

    if let Some(entry) = cached
        && entry.version == app.version
        && entry.package == "antigravity-app"
    {
        if cache::restore(platform, &entry, ARCHIVE_PATH).await.is_ok()
            && extract_archive(ARCHIVE_PATH).await.is_ok()
        {
            let _ = tokio::fs::remove_file(ARCHIVE_PATH).await;
            if let Some(bin) = find_app_binary().await {
                return Ok(Installed {
                    version: entry.version,
                    binary: bin,
                    source: Source::Cached,
                });
            }
        }
        let _ = tokio::fs::remove_file(ARCHIVE_PATH).await;
    }

    download_and_verify(app.url, ARCHIVE_PATH, app.hash).await?;
    extract_archive(ARCHIVE_PATH).await?;
    if !caller::by_hand() {
        let _ = cache::keep(platform, app.version, "antigravity-app", ARCHIVE_PATH).await;
    }
    let _ = tokio::fs::remove_file(ARCHIVE_PATH).await;

    let bin = find_app_binary()
        .await
        .ok_or_else(|| "Antigravity binary was not found after extracting archive".to_string())?;

    Ok(Installed {
        version: app.version.to_string(),
        binary: bin,
        source: Source::Downloaded,
    })
}

async fn install_cli() -> Result<(), String> {
    if tokio::fs::try_exists(Path::new(AGY_BIN))
        .await
        .unwrap_or(false)
    {
        return Ok(());
    }
    let cli = pinned_cli();
    let script = format!(
        "set -euo pipefail; \
         tmp=\"$(mktemp -d)\"; trap 'rm -rf \"$tmp\"' EXIT; \
         curl -fsSL '{url}' -o \"$tmp/agy.tar.gz\"; \
         printf '%s  %s\\n' '{sha512}' \"$tmp/agy.tar.gz\" | sha512sum -c -; \
         tar -xzf \"$tmp/agy.tar.gz\" -C \"$tmp\" antigravity; \
         mkdir -p \"$(dirname '{bin}')\"; \
         install -m 0755 \"$tmp/antigravity\" '{bin}'",
        url = cli.url,
        sha512 = cli.hash,
        bin = AGY_BIN,
    );
    let output = Command::new("bash")
        .arg("-c")
        .arg(script)
        .env("HOME", "/root")
        .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true")
        .output()
        .await
        .map_err(|error| format!("bash could not spawn to install agy: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "agy install failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

async fn download_and_verify(url: &str, dest: &str, expected_sha256: &str) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .build()
        .map_err(|error| error.to_string())?;
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("download request failed: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("download returned HTTP {}", response.status()));
    }
    let mut file = tokio::fs::File::create(dest)
        .await
        .map_err(|error| format!("failed creating {dest}: {error}"))?;
    let mut hasher = Sha256::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk.map_err(|error| format!("download stream failed: {error}"))?;
        hasher.update(&bytes);
        file.write_all(&bytes)
            .await
            .map_err(|error| format!("failed writing {dest}: {error}"))?;
    }
    file.flush()
        .await
        .map_err(|error| format!("failed flushing {dest}: {error}"))?;

    let digest = hasher.finalize();
    let mut actual_sha256 = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(actual_sha256, "{byte:02x}");
    }
    if actual_sha256 != expected_sha256 {
        let _ = tokio::fs::remove_file(dest).await;
        return Err(format!(
            "Antigravity archive checksum mismatch: expected {expected_sha256}, got {actual_sha256}"
        ));
    }
    Ok(())
}

async fn extract_archive(archive: &str) -> Result<(), String> {
    tokio::fs::create_dir_all(APP_DIR)
        .await
        .map_err(|error| format!("failed creating {APP_DIR}: {error}"))?;
    let output = Command::new("tar")
        .args(["-xzf", archive, "-C", APP_DIR, "--strip-components=1"])
        .output()
        .await
        .map_err(|error| format!("tar failed to spawn: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "tar extraction failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

async fn find_app_binary() -> Option<String> {
    for candidate in [
        "/opt/antigravity/antigravity-app",
        "/opt/antigravity/Antigravity",
        "/opt/antigravity/antigravity",
        "/opt/antigravity/bin/antigravity",
    ] {
        if tokio::fs::try_exists(Path::new(candidate))
            .await
            .unwrap_or(false)
        {
            return Some(candidate.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[test]
    fn pinned_artifacts_have_valid_checksums() {
        for cli in [&CLI_X64, &CLI_ARM64] {
            assert_eq!(cli.version, "1.6.0");
            assert_eq!(cli.hash.len(), 128);
            assert!(cli.hash.chars().all(|c| c.is_ascii_hexdigit()));
        }
        for app in [pinned_app("linux-x64"), pinned_app("linux-arm")] {
            assert_eq!(app.version, "2.42.0");
            assert_eq!(app.hash.len(), 64);
            assert!(app.hash.chars().all(|c| c.is_ascii_hexdigit()));
        }
    }

    #[tokio::test]
    async fn retries_install_after_transient_error() {
        let cell = OnceCell::const_new();
        let attempts = AtomicUsize::new(0);

        let err = retry_once(&cell, || async {
            attempts.fetch_add(1, Ordering::SeqCst);
            Err::<(), String>("network timeout".to_string())
        })
        .await;
        assert!(err.is_err());

        let ok = retry_once(&cell, || async {
            attempts.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
        .await;
        assert!(ok.is_ok());

        let cached = retry_once(&cell, || async {
            attempts.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
        .await;
        assert!(cached.is_ok());
        assert_eq!(attempts.load(Ordering::SeqCst), 2);
    }
}
