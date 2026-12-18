//! Persisting and restoring Antigravity App + CLI sign-in, settings,
//! keyring, and conversation state across container restarts.

use std::process::Stdio;

use tokio::process::Command;
use tokio::sync::{Notify, OnceCell};

use crate::{cache, caller};

const PATHS: [&str; 3] = [
    "root/.config/Antigravity",
    "root/.gemini",
    "root/.local/share/keyrings",
];

const EXCLUDE: [&str; 12] = [
    "Cache",
    "Code Cache",
    "GPUCache",
    "Dawn*Cache",
    "v8-code-cache",
    "Shared Dictionary",
    "blob_storage",
    "Crashpad",
    "sentry",
    "Singleton*",
    "logs",
    "*.log",
];

const KEY: &str = "state";
const ARCHIVE: &str = "/tmp/antigravity-state.tar.gz";

struct Restored {
    keeps: bool,
    sum: Option<String>,
}

static RESTORED: OnceCell<Restored> = OnceCell::const_new();
static LOOK: Notify = Notify::const_new();

pub async fn restored() {
    RESTORED.get_or_init(restore).await;
}

async fn restore() -> Restored {
    if caller::by_hand() {
        return Restored {
            keeps: false,
            sum: None,
        };
    }
    let entry = match cache::reach(KEY).await {
        Ok(Some(entry)) => entry,
        Ok(None) => {
            eprintln!("no saved Antigravity state found: starting fresh");
            return Restored {
                keeps: true,
                sum: None,
            };
        }
        Err(why) => {
            eprintln!("Antigravity saved state unreachable ({why}); starting fresh without saving");
            return Restored {
                keeps: false,
                sum: None,
            };
        }
    };

    let put = async {
        cache::restore(KEY, &entry, ARCHIVE).await?;
        tar(&["-xzf", ARCHIVE, "-C", "/"]).await
    }
    .await;
    let _ = tokio::fs::remove_file(ARCHIVE).await;
    match put {
        Ok(()) => {
            eprintln!("restored Antigravity state ({} bytes)", entry.bytes);
            Restored {
                keeps: true,
                sum: Some(entry.sha256),
            }
        }
        Err(why) => {
            eprintln!("could not restore Antigravity state ({why}); starting fresh");
            Restored {
                keeps: true,
                sum: None,
            }
        }
    }
}

pub fn look() {
    LOOK.notify_one();
}

pub async fn keep() {
    let restored = RESTORED.get_or_init(restore).await;
    if !restored.keeps {
        return;
    }
    let mut last = restored.sum.clone();
    loop {
        LOOK.notified().await;
        match snapshot(&last).await {
            Ok(Some(sum)) => {
                eprintln!("saved updated Antigravity state");
                last = Some(sum);
            }
            Ok(None) => {}
            Err(why) => eprintln!("failed saving Antigravity state: {why}"),
        }
    }
}

async fn snapshot(last: &Option<String>) -> Result<Option<String>, String> {
    let mut existing = Vec::new();
    for rel in PATHS {
        let abs = format!("/{rel}");
        if tokio::fs::try_exists(&abs).await.unwrap_or(false) {
            existing.push(rel);
        }
    }
    if existing.is_empty() {
        return Ok(None);
    }

    let mut args = vec![
        "--ignore-failed-read".to_string(),
        "-czf".to_string(),
        ARCHIVE.to_string(),
        "-C".to_string(),
        "/".to_string(),
    ];
    for pat in EXCLUDE {
        args.push(format!("--exclude={pat}"));
    }
    for path in existing {
        args.push(path.to_string());
    }

    let result = async {
        let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
        tar(&arg_refs).await?;
        let sum = sha256_file(ARCHIVE).await?;
        if last.as_deref() == Some(sum.as_str()) {
            return Ok(None);
        }
        let (stored_sum, _) = cache::keep(KEY, "state", "antigravity-state", ARCHIVE).await?;
        Ok(Some(stored_sum))
    }
    .await;

    let _ = tokio::fs::remove_file(ARCHIVE).await;
    result
}

async fn sha256_file(path: &str) -> Result<String, String> {
    use sha2::{Digest as _, Sha256};
    use tokio::io::AsyncReadExt as _;
    let mut file = tokio::fs::File::open(path)
        .await
        .map_err(|error| error.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).await.map_err(|error| error.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

async fn tar(args: &[&str]) -> Result<(), String> {
    let output = Command::new("tar")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|error| format!("tar failed to spawn: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "tar failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}
