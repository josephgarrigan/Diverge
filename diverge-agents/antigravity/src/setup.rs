//! Sign-in gate: holds runs until Google Antigravity is signed in on the tool's desktop.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::register;
use crate::request::{self, Standing};
use crate::tool::{self, Refused};

pub const EVERY: Duration = Duration::from_secs(3);
const LATER: Duration = Duration::from_secs(30);

static OPEN: AtomicBool = AtomicBool::new(false);
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

pub fn lost() {
    OPEN.store(false, Ordering::SeqCst);
}

fn text(agent_name: &str, frontend: Option<&str>, refusal: Option<&Value>) -> String {
    let place = match frontend {
        Some(frontend) => format!("[open the Antigravity tool frontend]({frontend})"),
        None => "open the Antigravity tool frontend".to_string(),
    };
    let mut text = format!(
        "Sign in to Google Antigravity for agent `{agent_name}`: {place} and complete Google sign-in in the desktop."
    );
    if let Some(refusal) = refusal {
        text.push_str(&format!("\n\nThe tool refused this agent: `{refusal}`"));
    }
    text
}

async fn ask(refusal: Option<&Value>) -> Option<Standing> {
    request::ask(&text(
        register::agent_name().unwrap_or("(unnamed)"),
        request::frontend().as_deref(),
        refusal,
    ))
    .await
}

enum Ended {
    Time,
    Answered,
    Over,
}

async fn wait(standing: &mut Option<Standing>) -> Ended {
    let heard = async {
        match standing.as_mut() {
            Some(standing) => match request::heard(standing).await {
                request::Ended::Answered => Ended::Answered,
                request::Ended::Over => Ended::Over,
            },
            None => std::future::pending().await,
        }
    };
    tokio::select! {
        ended = heard => ended,
        () = tokio::time::sleep(EVERY) => Ended::Time,
    }
}

pub async fn ready() {
    if OPEN.load(Ordering::SeqCst) {
        return;
    }
    let _one = ONE.lock().await;
    if OPEN.load(Ordering::SeqCst) {
        return;
    }
    let mut standing: Option<Standing> = None;
    let mut from = Instant::now();
    loop {
        let refusal = match tool::ping().await {
            Ok(true) => break,
            Ok(false) => None,
            Err(Refused::Answered(_, reason)) => Some(reason),
            Err(Refused::Unreached(_)) => {
                match wait(&mut standing).await {
                    Ended::Time => {}
                    Ended::Answered => standing = None,
                    Ended::Over => {
                        standing = None;
                        from = Instant::now() + LATER;
                    }
                }
                continue;
            }
            Err(Refused::Unregistered) => {
                tokio::time::sleep(EVERY).await;
                continue;
            }
        };

        if standing.is_none() && Instant::now() >= from {
            standing = ask(refusal.as_ref()).await;
            if standing.is_none() {
                from = Instant::now() + LATER;
            }
        }

        match wait(&mut standing).await {
            Ended::Time => {}
            Ended::Answered => standing = None,
            Ended::Over => {
                standing = None;
                from = Instant::now() + LATER;
            }
        }
    }

    if let Some(standing) = standing {
        request::withdraw(standing).await;
    }
    OPEN.store(true, Ordering::SeqCst);
}
