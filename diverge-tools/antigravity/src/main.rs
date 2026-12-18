//! `diverge-tool-antigravity`: hosts Google Antigravity App + `agy` in a
//! desktop container with noVNC sign-in, exposed per-agent MCP proxy, and
//! eager conversation watching.

mod agents;
mod api;
mod arguments;
mod cache;
mod caller;
mod desktop;
mod feed;
mod frontend;
mod install;
mod item;
mod links;
mod mcp;
mod proxy;
mod register;
mod state;
mod store;
mod watch;

use std::io::Write as _;
use std::sync::Arc;

use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::{StreamableHttpServerConfig, StreamableHttpService};

use crate::arguments::Arguments;

fn main() {
    let mut arguments = std::env::args_os().skip(1);
    let link = match (arguments.next(), arguments.next(), arguments.next()) {
        (None, None, None) => None,
        (Some(argument), None, None) if argument == "--schema" => return schema(),
        (Some(argument), Some(url), None) if argument == "--link" => {
            Some(url.to_string_lossy().into_owned())
        }
        _ => {
            let _ = writeln!(
                std::io::stderr(),
                "usage: diverge-tool-antigravity [--schema | --link <address>]"
            );
            std::process::exit(2);
        }
    };

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("the runtime could not be built");

    match link {
        Some(url) => {
            if let Err(why) = runtime.block_on(links::hand(url)) {
                let _ = writeln!(std::io::stderr(), "{why}");
                std::process::exit(1);
            }
        }
        None => runtime.block_on(serve()),
    }
}

fn schema() {
    let text = match serde_json::to_string_pretty(&schemars::schema_for!(Arguments)) {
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
        match install::installed().await {
            Ok(inst) => eprintln!(
                "Antigravity {} installed ({})",
                inst.version,
                inst.source.phrase()
            ),
            Err(why) => eprintln!("Antigravity install failed: {why}"),
        }
    });
    tokio::spawn(state::restored());
    tokio::spawn(state::keep());
    tokio::spawn(feed::run());
    tokio::spawn(desktop::run());

    let served = StreamableHttpService::new(
        || Ok(mcp::Server),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    );

    let app = axum::Router::new()
        .route("/register", axum::routing::post(register::register))
        .nest_service("/mcp", served)
        .route(api::PING, axum::routing::post(api::ping))
        .route(api::RUN, axum::routing::post(api::run))
        .route(api::ENQUEUE, axum::routing::post(api::enqueue))
        .merge(proxy::routes())
        .route(links::PATH, axum::routing::post(links::handed))
        .merge(frontend::routes());

    let address = if caller::by_hand() {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    };
    let listener = tokio::net::TcpListener::bind((
        address,
        diverge_sdk::container_proxy::inside::port(),
    ))
    .await
    .expect("the port could not be bound");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .expect("the server stopped unexpectedly");
}

#[cfg(test)]
mod diverge_doc_tests {
    use diverge_sdk::shared::containers::info::Document;

    #[test]
    fn diverge_md_parses_and_matches_schema() {
        let doc = Document::parse(include_str!("../.diverge/DIVERGE.md"), false)
            .expect("valid antigravity tool DIVERGE.md");
        let Document::Tool(tool) = doc else {
            panic!("expected tool document");
        };
        assert_eq!(tool.name, "antigravity");
        assert!(tool.frontend);
        assert!(tool.api);
        let expected = serde_json::to_value(schemars::schema_for!(crate::arguments::Arguments)).unwrap();
        assert_eq!(tool.schema, expected);
    }
}
