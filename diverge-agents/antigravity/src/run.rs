//! `POST /run` and `POST /enqueue` handlers for `diverge-agent-antigravity`.

use std::convert::Infallible;
use std::time::Duration;

use axum::Json;
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use diverge_sdk::container_proxy::inside::agent::{enqueue, run};
use diverge_sdk::provider::endpoints::containers::agents::run::server::response::AgenticLoopChunk;
use futures_util::Stream;
use serde_json::{Value, json};

use crate::convert::{Converted, notification};
use crate::pump::{self, Handed};
use crate::tool::{self, Refused};
use crate::{register, setup};

type Refusal = (StatusCode, Json<Value>);

const KEEP_ALIVE: Duration = Duration::from_secs(15);

fn refused(status: StatusCode, kind: &str, error: &str) -> Refusal {
    (
        status,
        Json(json!({ "kind": kind, "error": error })),
    )
}

fn tool_refusal(refused_err: Refused) -> Refusal {
    match refused_err {
        Refused::Unregistered => refused(StatusCode::CONFLICT, "unregistered", "no agent has been registered"),
        Refused::Answered(code, reason) => {
            let status = StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_GATEWAY);
            (
                status,
                Json(json!({ "kind": "tool", "status": code, "reason": reason })),
            )
        }
        Refused::Unreached(why) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "kind": "tool", "reason": why })),
        ),
    }
}

pub async fn run(
    Json(request): Json<run::request::Request>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, Refusal> {
    if register::tool().is_none() {
        return Err(refused(
            StatusCode::CONFLICT,
            "unregistered",
            "no agent has been registered",
        ));
    }

    let (autonomous, messages) = match request {
        run::request::Request::Chat { messages } => {
            if messages.is_empty() {
                return Err(refused(
                    StatusCode::BAD_REQUEST,
                    "content",
                    "a run needs a message",
                ));
            }
            (false, messages)
        }
        run::request::Request::Autonomous => (true, Vec::new()),
        run::request::Request::StructuredDecisions(_) => {
            return Err(refused(
                StatusCode::BAD_REQUEST,
                "content",
                "structured decisions are not supported by this agent",
            ));
        }
    };

    let Some(mut taken) = pump::begin(autonomous).await else {
        return Err(refused(
            StatusCode::CONFLICT,
            "busy",
            "a run is already in progress",
        ));
    };

    if !autonomous {
        setup::ready().await;
        if let Err(err) = tool::enqueue(&messages).await {
            if let Refused::Answered(409, _) = &err {
                setup::lost();
            }
            return Err(tool_refusal(err));
        }
        taken.posted();
    }

    Ok(Sse::new(async_stream::stream! {
        let mut taken = taken;
        while let Some(handed) = taken.next().await {
            match handed {
                Handed::Ended => break,
                Handed::Item(Converted::Idle) => break,
                Handed::Item(Converted::Error(msg)) => {
                    yield Ok(event(&notification(msg, true)));
                    break;
                }
                Handed::Item(Converted::Approval(_)) => {}
                Handed::Item(Converted::Chunks(chunks)) => {
                    for chunk in chunks {
                        yield Ok(event(&chunk));
                    }
                }
            }
        }
    })
    .keep_alive(KeepAlive::new().interval(KEEP_ALIVE)))
}

pub async fn enqueue(
    Json(request): Json<enqueue::request::Request>,
) -> Result<StatusCode, Refusal> {
    if register::tool().is_none() {
        return Err(refused(
            StatusCode::CONFLICT,
            "unregistered",
            "no agent has been registered",
        ));
    }
    if request.messages.is_empty() {
        return Err(refused(
            StatusCode::BAD_REQUEST,
            "content",
            "an enqueue needs a message",
        ));
    }
    setup::ready().await;
    match tool::enqueue(&request.messages).await {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(err) => {
            if let Refused::Answered(409, _) = &err {
                setup::lost();
            }
            Err(tool_refusal(err))
        }
    }
}

fn event(chunk: &AgenticLoopChunk) -> Event {
    match serde_json::to_string(chunk) {
        Ok(data) => Event::default().data(data),
        Err(error) => {
            let fatal = notification(
                json!({
                    "kind": "chunk",
                    "error": format!("chunk failed to serialize: {error}"),
                }),
                true,
            );
            Event::default().data(serde_json::to_string(&fatal).unwrap_or_default())
        }
    }
}
