//! The `agy` agent, as a Diverge container.
//!
//! Exposes `POST /register`, `POST /run`, and `POST /enqueue` on `127.0.0.1`
//! at [`diverge_sdk::container_proxy::inside::port()`], plus `--schema` for
//! generating `/.diverge/DIVERGE.md`.

mod agent;
mod claim;
mod config;
mod continuation;
mod login;
mod registration;
#[allow(dead_code)]
mod response;
mod spawn;

use std::convert::Infallible;
use std::io::Write as _;
use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::sse::{Event, Sse};
use diverge_sdk::container_proxy::inside::Client;
use diverge_sdk::container_proxy::inside::agent::{enqueue, run};
use diverge_sdk::container_proxy::inside::register;
use diverge_sdk::container_proxy::inside::register::response::Response;
use diverge_sdk::provider::endpoints::containers::agents::run::server::response::{
    AgenticLoopChunk, NotificationChunk,
};
use futures_util::{Stream, StreamExt as _};
use serde_json::Value;
use sqlx::PgPool;

use crate::agent::{Agent, Auth};
use crate::claim::Claim;
use crate::continuation::Continuation;

type Refusal = (StatusCode, Json<Value>);

fn main() {
    let mut arguments = std::env::args_os().skip(1);
    match (arguments.next(), arguments.next()) {
        (None, None) => {}
        (Some(argument), None) if argument == "--schema" => return schema(),
        _ => {
            let _ = writeln!(std::io::stderr(), "usage: diverge-agentic-loop-agy [--schema]");
            std::process::exit(2);
        }
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("the runtime could not be built");
    runtime.block_on(serve());
}

fn schema() {
    let text = match serde_json::to_string_pretty(&schemars::schema_for!(Agent)) {
        Ok(text) => text,
        Err(error) => {
            let _ = writeln!(std::io::stderr(), "{error}");
            std::process::exit(1);
        }
    };
    if let Err(error) = writeln!(std::io::stdout(), "{text}") {
        let _ = writeln!(std::io::stderr(), "{error}");
        std::process::exit(1);
    }
}

async fn serve() {
    tokio::spawn(async {
        let _ = spawn::installed().await;
    });

    let app = axum::Router::new()
        .route("/register", axum::routing::post(register))
        .route("/run", axum::routing::post(run))
        .route("/enqueue", axum::routing::post(enqueue))
        .with_state(Arc::new(Client::new()));

    let listener = tokio::net::TcpListener::bind((
        "127.0.0.1",
        diverge_sdk::container_proxy::inside::port(),
    ))
    .await
    .expect("the port could not be bound");
    axum::serve(listener, app)
        .await
        .expect("the server stopped unexpectedly");
}

async fn register(
    Json(request): Json<register::request::Request>,
) -> Result<(StatusCode, Json<Response>), Refusal> {
    let agent: Agent = match serde_json::from_value(request.arguments) {
        Ok(agent) => agent,
        Err(error) => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "kind": "agent",
                    "error": error.to_string(),
                })),
            ));
        }
    };
    if let Err(message) = agent.auth.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "kind": "auth",
                "error": message,
            })),
        ));
    }
    let dependencies = agent.dependencies.clone();
    match registration::register(agent) {
        Ok(()) => Ok((
            StatusCode::OK,
            Json(Response {
                dependencies,
                permissions: Vec::new(),
            }),
        )),
        Err(_) => Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "kind": "registered",
                "error": "the agent is registered, and it never changes",
            })),
        )),
    }
}

async fn run(
    State(client): State<Arc<Client>>,
    Json(request): Json<run::request::Request>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, Refusal> {
    let request = match request {
        run::request::Request::Chat { messages } => enqueue::request::Request { messages },
        run::request::Request::StructuredDecisions(_) => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "kind": "content",
                    "error": "structured decisions are not supported by this agent",
                })),
            ));
        }
        run::request::Request::Autonomous => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "kind": "content",
                    "error": "autonomous runs are not supported by this agent",
                })),
            ));
        }
    };

    let Some(agent) = registration::registered() else {
        return Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "kind": "unregistered",
                "error": "no agent has been registered",
            })),
        ));
    };

    let Ok(claim) = Claim::take().await else {
        return Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "kind": "busy",
                "error": "a run is in progress",
            })),
        ));
    };

    installed().await?;

    if request.messages.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "kind": "content",
                "error": "a run needs a message",
            })),
        ));
    }

    let mut blocks = Vec::new();
    for message in &request.messages {
        match spawn::blocks(&message.content) {
            Ok(converted) => blocks.extend(converted),
            Err(error) => return Err((StatusCode::BAD_REQUEST, Json(error))),
        }
    }

    let pool = match sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(&client.postgres_url(diverge_sdk::container_proxy::inside::Scope::Instance))
        .await
    {
        Ok(pool) => pool,
        Err(error) => {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "kind": "continuation",
                    "error": error.to_string(),
                })),
            ));
        }
    };

    if let Auth::GoogleOauth { files } = &agent.auth {
        let kept = match login::current(&pool, files).await {
            Ok(kept) => kept,
            Err(error) => {
                return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(error.message())));
            }
        };
        if let Err(error) = login::write_files(&kept).await {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "kind": "login",
                    "error": error.to_string(),
                })),
            ));
        }
    }

    let env = match config::prepare(&agent).await {
        Ok(env) => env,
        Err(error) => {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "kind": "config",
                    "error": error.to_string(),
                })),
            ));
        }
    };

    let conversation_id = match spawn::session_id().await {
        Some(id) => Some(id),
        None => match Continuation::load(&pool).await {
            Ok(None) => None,
            Ok(Some(continuation)) => {
                if let Err(error) = continuation.write().await {
                    return Err((
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({
                            "kind": "continuation",
                            "error": error.to_string(),
                        })),
                    ));
                }
                spawn::remember(continuation.conversation_id.clone()).await;
                Some(continuation.conversation_id)
            }
            Err(error) => {
                return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(error.message())));
            }
        },
    };

    let stream = match spawn::spawn(
        agent.clone(),
        conversation_id,
        request.messages,
        blocks,
        env,
        claim,
    )
    .await
    {
        Ok(stream) => stream,
        Err(error) => {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "kind": "spawn",
                    "error": error.to_string(),
                })),
            ));
        }
    };

    let mut stream = Box::pin(stream);
    let mut held: Vec<Value> = Vec::new();
    let first = loop {
        match stream.next().await {
            None => {
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(match held.pop() {
                        Some(last) => last,
                        None => serde_json::json!({
                            "kind": "empty_run",
                            "error": "agy exited without producing any event",
                        }),
                    }),
                ));
            }
            Some(Ok(chunk)) => break chunk,
            Some(Err(error)) => held.push(error.message()),
        }
    };

    Ok(Sse::new(async_stream::stream! {
        let mut progressed = assistant_chunk(&first);
        for message in held.drain(..) {
            yield Ok(event(&notification(message, false)));
        }
        yield Ok(event(&first));

        while let Some(item) = stream.next().await {
            match item {
                Ok(chunk) => {
                    for message in held.drain(..) {
                        yield Ok(event(&notification(message, false)));
                    }
                    progressed |= assistant_chunk(&chunk);
                    yield Ok(event(&chunk));
                }
                Err(error) => held.push(error.message()),
            }
        }

        // Persist rotated OAuth state regardless of whether assistant tokens streamed.
        if let Auth::GoogleOauth { files } = &agent.auth
            && let Err(chunk) = keep_login(&pool, files).await
        {
            yield Ok(event(&chunk));
        }

        match held.pop() {
            None => {
                if let Err(chunk) = harvest(&pool).await {
                    yield Ok(event(&chunk));
                }
            }
            Some(last) => {
                for message in held.drain(..) {
                    yield Ok(event(&notification(message, false)));
                }
                yield Ok(event(&notification(last, true)));
                if progressed
                    && let Err(chunk) = harvest(&pool).await
                {
                    yield Ok(event(&chunk));
                }
            }
        }
    }))
}

async fn enqueue(
    Json(request): Json<enqueue::request::Request>,
) -> Result<StatusCode, Refusal> {
    installed().await?;
    if request.messages.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "kind": "content",
                "error": "an enqueue needs a message",
            })),
        ));
    }
    let mut blocks = Vec::new();
    for message in &request.messages {
        match spawn::blocks(&message.content) {
            Ok(converted) => blocks.extend(converted),
            Err(error) => return Err((StatusCode::BAD_REQUEST, Json(error))),
        }
    }
    match spawn::enqueue(request.messages, blocks).await {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(spawn::Closed) => Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "kind": "closed",
                "error": "no run is open",
            })),
        )),
    }
}

async fn installed() -> Result<(), Refusal> {
    match spawn::installed().await {
        Ok(()) => Ok(()),
        Err(error) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "kind": "install",
                "error": error,
            })),
        )),
    }
}

async fn keep_login(
    pool: &PgPool,
    initial: &std::collections::BTreeMap<String, String>,
) -> Result<(), AgenticLoopChunk> {
    let left = login::read_back(initial).await.map_err(|error| {
        notification(
            serde_json::json!({
                "kind": "login",
                "error": format!("failed reading back updated OAuth state: {error}"),
            }),
            true,
        )
    })?;
    if !left.is_empty() {
        login::keep(pool, initial, &left)
            .await
            .map_err(|error| notification(error.message(), true))?;
    }
    Ok(())
}

async fn harvest(pool: &PgPool) -> Result<(), AgenticLoopChunk> {
    let Some(conversation_id) = spawn::session_id().await else {
        return Err(notification(
            serde_json::json!({
                "kind": "harvest",
                "error": "no event ever named the conversation_id",
            }),
            true,
        ));
    };
    let continuation = Continuation::read(conversation_id).await.map_err(|error| {
        notification(
            serde_json::json!({
                "kind": "harvest",
                "error": error.to_string(),
            }),
            true,
        )
    })?;
    continuation
        .save(pool)
        .await
        .map_err(|error| notification(error.message(), true))
}

fn assistant_chunk(chunk: &AgenticLoopChunk) -> bool {
    matches!(
        chunk,
        AgenticLoopChunk::AssistantReasoning(_)
            | AgenticLoopChunk::AssistantTextContent(_)
            | AgenticLoopChunk::AssistantImageContent(_)
            | AgenticLoopChunk::AssistantAudioContent(_)
            | AgenticLoopChunk::AssistantToolCall(_)
            | AgenticLoopChunk::AssistantRefusal(_)
    )
}

fn event(chunk: &AgenticLoopChunk) -> Event {
    match serde_json::to_string(chunk) {
        Ok(data) => Event::default().data(data),
        Err(error) => {
            let fatal = notification(
                serde_json::json!({
                    "kind": "chunk",
                    "error": format!("a chunk would not serialize: {error}"),
                }),
                true,
            );
            Event::default().data(serde_json::to_string(&fatal).unwrap_or_default())
        }
    }
}

fn notification(message: Value, is_fatal: bool) -> AgenticLoopChunk {
    AgenticLoopChunk::Notification(NotificationChunk {
        r#type: Default::default(),
        is_fatal,
        message,
        meta: None,
    })
}

#[cfg(test)]
mod diverge_doc_tests {
    use diverge_sdk::shared::containers::info::Document;

    #[test]
    fn diverge_md_parses_and_matches_schema() {
        let doc = Document::parse(include_str!("../.diverge/DIVERGE.md"), false)
            .expect("valid agy DIVERGE.md");
        let Document::Agent(agent) = doc else {
            panic!("expected agent document");
        };
        assert_eq!(agent.name, "agy");
        let expected = serde_json::to_value(schemars::schema_for!(crate::agent::Agent)).unwrap();
        assert_eq!(agent.schema, expected);
    }
}
