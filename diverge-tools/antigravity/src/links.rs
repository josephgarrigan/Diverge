//! Browser link handoff for Google OAuth sign-in from the remote desktop.

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::Mutex;

use axum::Json;
use axum::extract::ConnectInfo;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const PATH: &str = "/link";
const MOST: usize = 8;
const LONGEST: usize = 8 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct Link {
    pub id: u64,
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Handed {
    pub url: String,
}

static HELD: Mutex<(VecDeque<Link>, u64)> = Mutex::new((VecDeque::new(), 1));

pub fn held() -> Vec<Link> {
    HELD.lock()
        .map(|held| held.0.iter().cloned().collect())
        .unwrap_or_default()
}

pub fn end(id: u64) -> bool {
    let Ok(mut held) = HELD.lock() else {
        return false;
    };
    let before = held.0.len();
    held.0.retain(|link| link.id != id);
    held.0.len() != before
}

fn hold(url: &str) -> Result<(), &'static str> {
    if url.len() > LONGEST {
        return Err("the address is too long");
    }
    let lower = url.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err("only an http or https address is opened");
    }
    let Ok(mut held) = HELD.lock() else {
        return Err("the links are lost");
    };
    if held.0.iter().any(|link| link.url == url) {
        return Ok(());
    }
    let id = held.1;
    held.1 += 1;
    held.0.push_back(Link {
        id,
        url: url.to_string(),
    });
    while held.0.len() > MOST {
        held.0.pop_front();
    }
    Ok(())
}

pub async fn handed(
    ConnectInfo(from): ConnectInfo<SocketAddr>,
    Json(handed): Json<Handed>,
) -> (StatusCode, Json<Value>) {
    if !from.ip().is_loopback() {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "a link is handed in from the container itself" })),
        );
    }
    match hold(&handed.url) {
        Ok(()) => {
            eprintln!("a link is held for a person's browser");
            (StatusCode::OK, Json(json!({})))
        }
        Err(why) => (StatusCode::BAD_REQUEST, Json(json!({ "error": why }))),
    }
}

pub async fn hand(url: String) -> Result<(), String> {
    let to = format!(
        "http://127.0.0.1:{}{PATH}",
        diverge_sdk::container_proxy::inside::port()
    );
    let answer = reqwest::Client::builder()
        .no_proxy()
        .build()
        .map_err(|error| error.to_string())?
        .post(&to)
        .json(&Handed { url })
        .send()
        .await
        .map_err(|error| format!("the tool's program was not reached: {error}"))?;
    if answer.status().is_success() {
        Ok(())
    } else {
        Err(format!(
            "the link was refused: {}",
            answer.text().await.unwrap_or_default()
        ))
    }
}
