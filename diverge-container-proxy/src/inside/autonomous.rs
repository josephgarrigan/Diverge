//! A run the program asks for itself: `POST /autonomous`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;

use crate::agent::Cmd;
use crate::begin::Family;
use crate::proxy::Proxy;

/// The program's ask for a run of its own, as
/// [`Client::autonomous`](diverge_sdk::container_proxy::inside::Client::autonomous)
/// states it. The rules:
///
/// 1. **Asked of a container that has begun.** An ask before the
///    begin waits for it, as a dial of the civilization does.
/// 2. **An agent container's alone.** A tool container's proxy
///    answers `404`: it runs no loop.
/// 3. **`204`: the ask is the driver's.** It starts the run when no
///    run is open, and after the open one ends otherwise, one run
///    however many asks come before it starts.
pub async fn serve(State(proxy): State<Arc<Proxy>>) -> StatusCode {
    // Rule 1.
    let Some(begun) = proxy.begun().await else {
        return StatusCode::NOT_FOUND;
    };
    // Rule 2.
    if begun.family != Family::Agents {
        return StatusCode::NOT_FOUND;
    }
    // Rule 3.
    match proxy.commands() {
        Some(commands) if commands.send(Cmd::Autonomous).is_ok() => StatusCode::NO_CONTENT,
        _ => StatusCode::NOT_FOUND,
    }
}
