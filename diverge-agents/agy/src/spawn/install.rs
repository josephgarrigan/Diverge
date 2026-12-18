//! One-time pinned `agy` CLI installation at container startup.
//!
//! Caches only successful installations so transient startup network failures
//! retry cleanly on the next run without restarting the container.

use std::future::Future;
use std::path::Path;

use tokio::process::Command;
use tokio::sync::OnceCell;

pub const AGY_BIN: &str = "/root/.local/bin/agy";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PinnedCli {
    pub version: &'static str,
    pub url: &'static str,
    pub sha512: &'static str,
}

const CLI_X64: PinnedCli = PinnedCli {
    version: "1.6.0",
    url: "https://storage.googleapis.com/antigravity-public/antigravity-cli/1.6.0-6289397793030144/linux-x64/cli_linux_x64.tar.gz",
    sha512: "213ec4765c6d34a570a65755ab67ffb3f64888be7481e2359873aaaa828a99bda23e8b982375a560d05026b52fa12a4750e791b129b78659a35a4fc0669ca843",
};

const CLI_ARM64: PinnedCli = PinnedCli {
    version: "1.6.0",
    url: "https://storage.googleapis.com/antigravity-public/antigravity-cli/1.6.0-6289397793030144/linux-arm/cli_linux_arm64.tar.gz",
    sha512: "ca6f71b519e4d00c010dc15895c49eddf51cd7701cd2a8c2629b2fa29d5e5f383600988d18f240531cf4318561315e2f133e51cb92d6e7b28043a152de8a4564",
};

pub fn pinned_cli() -> &'static PinnedCli {
    match std::env::consts::ARCH {
        "aarch64" => &CLI_ARM64,
        _ => &CLI_X64,
    }
}

static INSTALL: OnceCell<()> = OnceCell::const_new();

pub async fn installed() -> Result<(), String> {
    retry_once(&INSTALL, install).await.copied()
}

async fn retry_once<T, F, Fut>(cell: &OnceCell<T>, init: F) -> Result<&T, String>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<T, String>>,
{
    cell.get_or_try_init(init).await
}

async fn install() -> Result<(), String> {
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
        sha512 = cli.sha512,
        bin = AGY_BIN,
    );
    let output = Command::new("bash")
        .arg("-c")
        .arg(script)
        .env("HOME", crate::login::HOME_DIR)
        .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true")
        .output()
        .await
        .map_err(|error| format!("bash could not be spawned to install agy: {error}"))?;

    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "agy install failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[test]
    fn pinned_manifests_carry_valid_sha512_hex() {
        for cli in [&CLI_X64, &CLI_ARM64] {
            assert_eq!(cli.version, "1.6.0");
            assert_eq!(cli.sha512.len(), 128);
            assert!(cli.sha512.chars().all(|c| c.is_ascii_hexdigit()));
            assert!(cli.url.starts_with("https://storage.googleapis.com/"));
        }
    }

    #[tokio::test]
    async fn retries_after_transient_install_failure() {
        let cell = OnceCell::const_new();
        let attempts = AtomicUsize::new(0);

        let first = retry_once(&cell, || async {
            attempts.fetch_add(1, Ordering::SeqCst);
            Err::<(), String>("transient network error".to_string())
        })
        .await;
        assert!(first.is_err());

        let second = retry_once(&cell, || async {
            attempts.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
        .await;
        assert!(second.is_ok());

        let third = retry_once(&cell, || async {
            attempts.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
        .await;
        assert!(third.is_ok());
        assert_eq!(attempts.load(Ordering::SeqCst), 2);
    }
}
