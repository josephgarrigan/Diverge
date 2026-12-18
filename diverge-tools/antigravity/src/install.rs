//! Runtime installation and Postgres caching of Antigravity App and `agy` CLI.

use std::path::Path;

use futures_util::StreamExt as _;
use tokio::io::AsyncWriteExt as _;
use tokio::process::Command;
use tokio::sync::OnceCell;

use crate::{cache, caller};

pub const APP_DIR: &str = "/opt/antigravity";
pub const AGY_BIN: &str = "/root/.local/bin/agy";

const GETTING_STARTED_URL: &str = "https://antigravity.google/docs/getting-started.md";
const CLI_INSTALL_URL: &str = "https://antigravity.google/cli/install.sh";

const FALLBACK_VERSION: &str = "2.41.2";
const FALLBACK_X64_URL: &str = "https://storage.googleapis.com/antigravity-public/antigravity-hub/2.41.2-6477684595884032/linux-x64/Antigravity.tar.gz";
const FALLBACK_ARM_URL: &str = "https://storage.googleapis.com/antigravity-public/antigravity-hub/2.41.2-6477684595884032/linux-arm/Antigravity.tar.gz";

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

static INSTALLED: OnceCell<Result<Installed, String>> = OnceCell::const_new();

pub async fn installed() -> &'static Result<Installed, String> {
    INSTALLED.get_or_init(ensure_installed).await
}

pub fn platform_key() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" => "linux-arm",
        _ => "linux-x64",
    }
}

async fn ensure_installed() -> Result<Installed, String> {
    install_cli().await?;

    if let Some(bin) = find_app_binary().await {
        return Ok(Installed {
            version: FALLBACK_VERSION.to_string(),
            binary: bin,
            source: Source::Preinstalled,
        });
    }

    let platform = platform_key();
    let (version, url) = resolve_download(platform).await;

    let cached = if caller::by_hand() {
        None
    } else {
        cache::reach(platform).await.ok().flatten()
    };

    if let Some(entry) = cached
        && entry.version == version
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

    download_file(&url, ARCHIVE_PATH).await?;
    extract_archive(ARCHIVE_PATH).await?;
    if !caller::by_hand() {
        let _ = cache::keep(platform, &version, "antigravity-app", ARCHIVE_PATH).await;
    }
    let _ = tokio::fs::remove_file(ARCHIVE_PATH).await;

    let bin = find_app_binary()
        .await
        .ok_or_else(|| "Antigravity binary was not found after extracting archive".to_string())?;

    Ok(Installed {
        version,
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
    let script = format!("curl -fsSL {CLI_INSTALL_URL} | bash -s -- --skip-path --skip-aliases");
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

async fn resolve_download(platform: &str) -> (String, String) {
    let fallback_url = if platform == "linux-arm" {
        FALLBACK_ARM_URL
    } else {
        FALLBACK_X64_URL
    };

    let Ok(client) = reqwest::Client::builder().build() else {
        return (FALLBACK_VERSION.to_string(), fallback_url.to_string());
    };
    let Ok(resp) = client.get(GETTING_STARTED_URL).send().await else {
        return (FALLBACK_VERSION.to_string(), fallback_url.to_string());
    };
    let Ok(body) = resp.text().await else {
        return (FALLBACK_VERSION.to_string(), fallback_url.to_string());
    };

    if let Some((ver, url)) = parse_linux_tarball(&body, platform) {
        (ver, url)
    } else {
        (FALLBACK_VERSION.to_string(), fallback_url.to_string())
    }
}

pub fn parse_linux_tarball(markdown: &str, platform: &str) -> Option<(String, String)> {
    let needle = format!("/{platform}/Antigravity.tar.gz");
    let prefix = "https://storage.googleapis.com/antigravity-public/antigravity-hub/";
    let end_idx = markdown.find(&needle)? + needle.len();
    let start_idx = markdown[..end_idx].rfind(prefix)?;
    let url = markdown[start_idx..end_idx].to_string();
    let rest = &url[prefix.len()..];
    let folder = rest.split('/').next()?;
    let version = folder.split('-').next()?.to_string();
    if version.is_empty() {
        return None;
    }
    Some((version, url))
}

async fn download_file(url: &str, dest: &str) -> Result<(), String> {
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
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk.map_err(|error| format!("download stream failed: {error}"))?;
        file.write_all(&bytes)
            .await
            .map_err(|error| format!("failed writing {dest}: {error}"))?;
    }
    file.flush()
        .await
        .map_err(|error| format!("failed flushing {dest}: {error}"))?;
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
    use super::*;

    #[test]
    fn parses_linux_tarball_from_getting_started() {
        let md = "Download [Linux](https://storage.googleapis.com/antigravity-public/antigravity-hub/2.41.2-6477684595884032/linux-x64/Antigravity.tar.gz)";
        let got = parse_linux_tarball(md, "linux-x64").unwrap();
        assert_eq!(got.0, "2.41.2");
        assert!(got.1.ends_with("/linux-x64/Antigravity.tar.gz"));
    }
}
