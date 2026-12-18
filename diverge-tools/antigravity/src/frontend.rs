//! Remote desktop frontend beneath `/frontend` (noVNC + OAuth links + agent setup).

use axum::Router;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::StatusCode;
use axum::response::{Html, Redirect, Response};
use axum::routing::{get, post};
use futures_util::{SinkExt as _, StreamExt as _};
use serde_json::json;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tower_http::services::ServeDir;

use crate::{agents, desktop, links, state, store};

const PAGE: &str = include_str!("page.html");
const NOVNC: &str = "/usr/share/novnc";

pub fn routes() -> Router {
    Router::new()
        .route("/frontend", get(|| async { Redirect::permanent("/frontend/") }))
        .route("/frontend/", get(|| async { Html(PAGE) }))
        .route("/frontend/status", get(status))
        .route("/frontend/links/{id}", post(ended))
        .route("/frontend/vnc", get(socket))
        .nest_service("/frontend/novnc", ServeDir::new(NOVNC))
}

async fn status() -> axum::Json<serde_json::Value> {
    let mut status = serde_json::to_value(desktop::status()).unwrap_or_else(|_| json!({}));
    let signed_in = agents::is_signed_in().await;
    let setup = match store::all().await {
        Ok(list) => {
            let mut entries = Vec::new();
            for agent in &list {
                entries.push(json!({
                    "agent_name": agent.agent_name,
                    "conversation_id": agent.conversation_id,
                    "instruction": agents::instruction(agent).await,
                }));
            }
            Some(entries)
        }
        Err(_) => None,
    };

    if let Some(members) = status.as_object_mut() {
        members.insert("signed_in".to_string(), json!(signed_in));
        members.insert("links".to_string(), json!(links::held()));
        if let Some(setup) = setup {
            members.insert("setup".to_string(), json!(setup));
        }
    }
    axum::Json(status)
}

async fn ended(axum::extract::Path(id): axum::extract::Path<u64>) -> StatusCode {
    if links::end(id) {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

async fn socket(upgrade: WebSocketUpgrade) -> Response {
    upgrade.protocols(["binary"]).on_upgrade(bridge)
}

async fn bridge(socket: WebSocket) {
    let Ok(display) = tokio::net::TcpStream::connect(("127.0.0.1", desktop::VNC_PORT)).await else {
        return;
    };
    let (mut vnc_read, mut vnc_write) = display.into_split();
    let (mut ws_write, mut ws_read) = socket.split();

    let to_vnc = async {
        while let Some(Ok(msg)) = ws_read.next().await {
            match msg {
                Message::Binary(bytes) => {
                    if vnc_write.write_all(&bytes).await.is_err() {
                        break;
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    };

    let from_vnc = async {
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            match vnc_read.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if ws_write
                        .send(Message::Binary(buf[..n].to_vec().into()))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
            }
        }
    };

    tokio::select! {
        _ = to_vnc => {}
        _ = from_vnc => {}
    }

    // Persist any sign-in or settings changes made while the desktop was open.
    state::look();
}
