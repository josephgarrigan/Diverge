//! Virtual display (`Xvnc`), unlocked D-Bus keyring, Openbox WM, and
//! Antigravity App supervisor inside the tool container.

use std::process::Stdio;
use std::sync::{OnceLock, RwLock};
use std::time::Duration;

use serde::Serialize;
use tokio::process::Command;

use crate::{install, state};

pub const DISPLAY: &str = ":1";
pub const VNC_PORT: u16 = 5901;
const AGAIN: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub display: bool,
    pub state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

static STATUS: RwLock<Status> = RwLock::new(Status {
    display: false,
    state: "starting",
    detail: None,
});

static DBUS_ADDR: OnceLock<String> = OnceLock::new();

pub fn status() -> Status {
    STATUS
        .read()
        .map(|s| s.clone())
        .unwrap_or(Status {
            display: false,
            state: "failed",
            detail: Some("status lock poisoned".to_string()),
        })
}

pub fn dbus_address() -> Option<&'static str> {
    DBUS_ADDR.get().map(String::as_str)
}

fn set_status(state: &'static str, detail: Option<String>) {
    if let Ok(mut s) = STATUS.write() {
        s.state = state;
        s.detail = detail;
    }
}

fn set_display(up: bool) {
    if let Ok(mut s) = STATUS.write() {
        s.display = up;
    }
}

pub async fn run() {
    if let Err(why) = up().await {
        eprintln!("desktop failed: {why}");
        set_status("failed", Some(why));
    }
}

async fn up() -> Result<(), String> {
    // Wait for saved ~/.config/Antigravity, ~/.gemini, ~/.local/share/keyrings restore
    state::restored().await;

    // 1. Start Xvnc on :1 (loopback only, no auth — gated by Diverge frontend)
    let mut xvnc = Command::new("Xvnc")
        .args([
            DISPLAY,
            "-rfbport",
            "5901",
            "-localhost",
            "-SecurityTypes",
            "None",
            "-AlwaysShared",
            "-AcceptSetDesktopSize",
            "-geometry",
            "1280x800",
            "-depth",
            "24",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("Xvnc could not start: {e}"))?;

    wait_for_x().await?;
    set_display(true);

    // 2. Start D-Bus session bus
    let dbus_out = Command::new("dbus-launch")
        .arg("--sh-syntax")
        .output()
        .await
        .map_err(|e| format!("dbus-launch failed: {e}"))?;
    let dbus_text = String::from_utf8_lossy(&dbus_out.stdout);
    let bus = parse_dbus_address(&dbus_text)
        .ok_or_else(|| "dbus-launch did not print DBUS_SESSION_BUS_ADDRESS".to_string())?;
    let _ = DBUS_ADDR.set(bus.clone());

    // 3. Start and unlock gnome-keyring-daemon on that D-Bus session
    let _ = Command::new("sh")
        .arg("-c")
        .arg("printf '' | gnome-keyring-daemon --unlock --components=secrets >/dev/null 2>&1 || true")
        .env("DISPLAY", DISPLAY)
        .env("DBUS_SESSION_BUS_ADDRESS", &bus)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await;

    // 4. Start Openbox and register link handoff browser
    let mut openbox = Command::new("openbox")
        .env("DISPLAY", DISPLAY)
        .env("DBUS_SESSION_BUS_ADDRESS", &bus)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("openbox could not start: {e}"))?;

    let _ = Command::new("xdg-settings")
        .args(["set", "default-web-browser", "tool-browser.desktop"])
        .env("DISPLAY", DISPLAY)
        .env("DBUS_SESSION_BUS_ADDRESS", &bus)
        .output()
        .await;

    // 5. Wait for Antigravity App + agy install
    set_status("installing", Some("Installing Google Antigravity...".to_string()));
    let installed = match install::installed().await {
        Ok(inst) => inst.clone(),
        Err(why) => {
            set_status("failed", Some(why.clone()));
            return Err(why.clone());
        }
    };
    eprintln!(
        "Antigravity {} ready ({})",
        installed.version,
        installed.source.phrase()
    );

    // 6. Supervise Antigravity App
    loop {
        set_status("running", None);
        let mut child = Command::new(&installed.binary)
            .args(["--no-sandbox", "--disable-dev-shm-usage"])
            .env("DISPLAY", DISPLAY)
            .env("DBUS_SESSION_BUS_ADDRESS", &bus)
            .env("HOME", "/root")
            .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true")
            .env("BROWSER", "/usr/local/bin/tool-browser")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| format!("Antigravity App failed to spawn: {e}"))?;

        tokio::select! {
            status = child.wait() => {
                eprintln!("Antigravity App exited ({status:?}); restarting");
                set_status("restarting", None);
            }
            _ = xvnc.wait() => {
                return Err("Xvnc display exited".to_string());
            }
            _ = openbox.wait() => {
                return Err("openbox window manager exited".to_string());
            }
        }
        tokio::time::sleep(AGAIN).await;
    }
}

async fn wait_for_x() -> Result<(), String> {
    for _ in 0..40 {
        let ok = Command::new("xdpyinfo")
            .env("DISPLAY", DISPLAY)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await
            .is_ok_and(|s| s.success());
        if ok {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    Err("Xvnc did not become ready in time".to_string())
}

fn parse_dbus_address(output: &str) -> Option<String> {
    for line in output.lines() {
        if let Some(rest) = line.strip_prefix("DBUS_SESSION_BUS_ADDRESS=") {
            let trimmed = rest.trim().trim_end_matches(';').trim_matches('\'').trim_matches('"');
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}
