//! One-time `agy` CLI installation at container startup.

use std::path::Path;

use tokio::process::Command;
use tokio::sync::OnceCell;

pub const AGY_BIN: &str = "/root/.local/bin/agy";
const INSTALL_URL: &str = "https://antigravity.google/cli/install.sh";

static INSTALL: OnceCell<Result<(), String>> = OnceCell::const_new();

pub async fn installed() -> &'static Result<(), String> {
    INSTALL.get_or_init(install).await
}

async fn install() -> Result<(), String> {
    if tokio::fs::try_exists(Path::new(AGY_BIN))
        .await
        .unwrap_or(false)
    {
        return Ok(());
    }

    let script = format!(
        "curl -fsSL {INSTALL_URL} | bash -s -- --skip-path --skip-aliases"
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
