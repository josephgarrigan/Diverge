//! The proxy inside a Diverge container.
//!
//! One program beside every container's own entrypoint, speaking the
//! SDK's [`container_proxy_endpoints`] wire with the provider's
//! server over ONE WebSocket, dialled once on `14979` for the
//! container's life. On it the server opens scopes — the begin, every
//! tree, read, write, command and shell — and the proxy
//! answers each; on the begin scope the proxy opens
//! channels of its own for
//! everything the container asks of the world outside: its database
//! connections, its civilization connections, an agent container's tool
//! calls outward.
//!
//! The program beside the proxy sees none of that. On the loopback
//! at `80` it finds a fully compliant MCP server at `/mcp` — an agent
//! container's, a tool container's program being answered that it
//! makes no tool call outward — and the civilization protocol as a
//! WebSocket at `/civilization`, either kind of container's; at `81`, `82`
//! and `83` a pgwire listener each that is, to its driver, the
//! container's `instance`, `template` and `image` database. Each of those
//! becomes one channel on the begin scope, and nothing the program
//! dials has to know.
//!
//! For either kind of container the proxy registers the arguments,
//! the id of the template the container is made from, which record
//! of that template it is, and the image
//! it runs, as the server's begin carried them,
//! with the program's own server on the loopback when the server
//! begins.
//! What the arguments may be is the image's `/.diverge/DIVERGE.md`, which is
//! read of the image and not of the container: the proxy answers it
//! to nobody, and reads it only to learn whether the image serves a
//! frontend or an API. It says on the begin's main stream when the container
//! goes active and inactive — an agent's loop begun and ended, a
//! tool's first exchange in and last out. It sets
//! nothing under `_meta` on any MCP exchange it relays, in either
//! direction, and nothing on any chunk the agent says: who is on
//! either end is the civilization's to attest, not the proxy's — but for
//! the `initialize` of each MCP session it opens to a tool container's
//! server, which carries the caller the civilization named for that session. For an
//! agent container the proxy is also the loop's keeper: it holds the
//! queue every enqueue joins, starts a run when none runs and hands
//! each message to the run in flight when one does, and relays every
//! chunk the agent says onto the begin scope's main stream. For a
//! tool container it is the callers' MCP client — one session per
//! caller, one exchange per channel the server opens.
//!
//! [`container_proxy_endpoints`]: diverge_sdk::container_proxy::outside

mod agent;
mod answer;
mod ask;
mod begin;
mod connection;
mod encode;
mod filesystem;
mod info;
mod inside;
mod own;
mod paths;
mod program;
mod proxy;
mod reply;
mod serve;
mod tool;

use std::future::IntoFuture as _;
use std::sync::Arc;

use diverge_sdk::container_proxy::inside::{INSIDE_PORT, Scope};
use diverge_sdk::container_proxy::outside::OUTSIDE_PORT;
use futures_util::future;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use axum::serve::ListenerExt as _;
use tokio::net::TcpListener;

fn main() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("the runtime could not be built");
    runtime.block_on(run());
}

async fn run() {
    let proxy = Arc::new(proxy::Proxy::new());

    // rmcp's own table of the agent's sessions. The service removes a
    // session from the table when it ends, so the table holds the live
    // sessions and never every one seen.
    //
    // No session ends by a clock. rmcp's defaults have two, and both
    // are off: one for a session whose `initialize` has not finished
    // within a minute, and one for a session that is idle.
    //
    // No session ends for being idle. rmcp's default ends one after
    // five minutes in which the client sent nothing and the server
    // sent nothing, and a tool call in flight is exactly that: the
    // program asked, and waits. A call that took longer had its
    // session ended under it, and its answer had nowhere to go. That
    // default is for a server behind a network proxy, whose
    // connections die unsaid; the program here is beside this proxy,
    // on the loopback, and a session of its ends when the program
    // ends it or the container does.
    let mut sessions = LocalSessionManager::default();
    sessions.session_config.keep_alive = None;
    sessions.session_config.init_timeout = None;
    // Nor is a request of the program's refused for its size here:
    // rmcp's bound is 4 MiB, and the protocol's is stated where the
    // request goes out.
    let requests = StreamableHttpServerConfig::default().with_max_request_body_bytes(usize::MAX);
    let mcp = StreamableHttpService::new(
        {
            let proxy = Arc::clone(&proxy);
            move || Ok(inside::mcp::Handler::new(Arc::clone(&proxy)))
        },
        Arc::new(sessions),
        requests,
    );

    // The server's side: the one connection, at the root.
    let outside = axum::Router::new()
        .route("/", axum::routing::any(connection::accept))
        .with_state(Arc::clone(&proxy));

    // The program's side: what the program beside the proxy dials.
    let inside = axum::Router::new()
        .route("/civilization", axum::routing::any(inside::civilization::serve))
        .route("/autonomous", axum::routing::post(inside::autonomous::serve))
        .nest_service("/mcp", mcp)
        .with_state(Arc::clone(&proxy));

    // Every listener or none: a proxy that could answer asks but not
    // take the driver's connections to one of its databases, or serve
    // the server but not the program, would be a proxy that is
    // sometimes there.
    let (outside_listener, inside_listener, scopes) = future::try_join3(
        TcpListener::bind(("0.0.0.0", OUTSIDE_PORT)),
        TcpListener::bind(("127.0.0.1", INSIDE_PORT)),
        future::try_join_all(
            Scope::ALL.map(|scope| async move {
                TcpListener::bind(("127.0.0.1", scope.port())).await.map(|listener| (listener, scope))
            }),
        ),
    )
    .await
    .expect("a port could not be bound");

    for (listener, scope) in scopes {
        tokio::spawn(inside::postgres::accept(listener, scope, Arc::clone(&proxy)));
    }

    // What is written is sent at once, by either listener: a frame held
    // back for an acknowledgement would wait on every exchange.
    let at_once = |socket: &mut tokio::net::TcpStream| {
        let _ = socket.set_nodelay(true);
    };
    future::try_join(
        axum::serve(outside_listener.tap_io(at_once), outside).into_future(),
        axum::serve(inside_listener.tap_io(at_once), inside).into_future(),
    )
    .await
    .expect("the server stopped unexpectedly");
}
