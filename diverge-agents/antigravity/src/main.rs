//! `diverge-agent-antigravity`: Diverge agent container connecting to
//! Google Antigravity App via `diverge-tool-antigravity`.

mod approvals;
mod arguments;
mod convert;
mod pump;
mod register;
mod request;
mod run;
mod setup;
mod tool;

use std::io::Write as _;

use crate::arguments::Arguments;

fn main() {
    let mut arguments = std::env::args_os().skip(1);
    match (arguments.next(), arguments.next()) {
        (None, None) => {}
        (Some(argument), None) if argument == "--schema" => return schema(),
        _ => {
            let _ = writeln!(std::io::stderr(), "usage: diverge-agent-antigravity [--schema]");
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
    let app = axum::Router::new()
        .route("/register", axum::routing::post(register::register))
        .route("/run", axum::routing::post(run::run))
        .route("/enqueue", axum::routing::post(run::enqueue));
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

#[cfg(test)]
mod diverge_doc_tests {
    use diverge_sdk::shared::containers::info::Document;

    #[test]
    fn diverge_md_parses_and_matches_schema() {
        let doc = Document::parse(include_str!("../.diverge/DIVERGE.md"), false)
            .expect("valid antigravity agent DIVERGE.md");
        let Document::Agent(agent) = doc else {
            panic!("expected agent document");
        };
        assert_eq!(agent.name, "antigravity");
        let expected = serde_json::to_value(schemars::schema_for!(crate::arguments::Arguments)).unwrap();
        assert_eq!(agent.schema, expected);
    }
}
