//! `corpus`, as a tool container: one domain's entries and
//! determinations, kept as revisions and receipts.
//!
//! An entry is a urn and its revisions; a determination is what may
//! happen, and every change of answer is a receipt. Both chains link
//! each row to the one before it by hash, so the bytes on disk either
//! recompute to the head or they do not.
//!
//! The program is an HTTP server on the container's loopback, at the
//! port [`diverge_sdk::container_proxy::inside::port()`] names, and the
//! proxy beside it is its only caller: `POST /register` once, and the
//! MCP server at `/mcp`. `--schema`, the program's one argument, prints
//! the JSON Schema of the arguments it takes, which is the `schema` of
//! the image's `/.diverge/DIVERGE.md` frontmatter.
//!
//! # Nothing of the proxy's before a tool is called
//!
//! The host injects the proxy at runtime, and it may not be up until a
//! request comes. So nothing here touches it at registration: the
//! compartment is reached on the first tool call, and kept.

mod arguments;
mod caller;
mod corpus;
mod failure;
mod register;
mod store;
mod tools;

use std::io::Write as _;
use std::sync::Arc;

use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::{StreamableHttpServerConfig, StreamableHttpService};

use crate::arguments::Arguments;
use crate::corpus::Corpus;

/// The program: the server, or — on `--schema` — the schema.
///
/// `--schema` alone prints the JSON Schema of [`Arguments`] on stdout
/// and exits 0; no argument is the server, for the container's life;
/// anything else is a usage line on stderr and exit 2. The image's
/// entrypoint never passes the argument: it exists so `/.diverge/DIVERGE.md`
/// is written from the type the registration reads.
fn main() {
    let mut arguments = std::env::args_os().skip(1);
    match (arguments.next(), arguments.next()) {
        (None, None) => {}
        (Some(argument), None) if argument == "--schema" => return schema(),
        _ => {
            let _ = writeln!(std::io::stderr(), "usage: corpus [--schema]");
            std::process::exit(2);
        }
    }
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("the runtime could not be built");
    runtime.block_on(serve());
}

/// `--schema`: the JSON Schema of [`Arguments`], pretty-printed on
/// stdout with a trailing newline; a failure to write it is said on
/// stderr and exit 1, never a partial schema passed off as the answer.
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

/// The server, for the container's life, bound on the loopback: the
/// proxy is the only thing that dials it, and it is beside it. Every
/// MCP session the proxy opens shares one [`Corpus`], so the database
/// pool is made once.
async fn serve() {
    let corpus = Corpus::new();
    let mcp = StreamableHttpService::new(move || Ok(corpus.clone()), Arc::new(LocalSessionManager::default()), StreamableHttpServerConfig::default());
    let app = axum::Router::new()
        .route("/register", axum::routing::post(register::register))
        .nest_service("/mcp", mcp);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", diverge_sdk::container_proxy::inside::port())).await.expect("the port could not be bound");
    axum::serve(listener, app).await.expect("the server stopped unexpectedly");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The image's document carries the schema of the arguments this
    /// program reads: `--schema` and `/.diverge/DIVERGE.md` agree, so a
    /// hand-edited schema cannot drift from the type the registration
    /// decodes.
    #[test]
    fn the_document_carries_the_type_schema() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".diverge/DIVERGE.md");
        let document = std::fs::read_to_string(&path).expect("the image's document is beside the crate");
        let mut parts = document.splitn(3, "---");
        assert_eq!(parts.next(), Some(""), "the document opens with its frontmatter");
        let frontmatter = parts.next().expect("the frontmatter is between the first two rules");
        let frontmatter: serde_json::Value = serde_json::from_str(frontmatter).expect("the frontmatter is JSON");
        assert_eq!(frontmatter["type"], serde_json::json!("tool"));
        assert_eq!(frontmatter["name"], serde_json::json!("corpus"));
        assert_eq!(frontmatter["scope"], serde_json::json!("template"));
        let described = serde_json::to_value(schemars::schema_for!(Arguments)).expect("the type's schema is JSON");
        assert_eq!(frontmatter["schema"], described, "the document's schema is the arguments'");
        // And the document parses as what the daemon reads it as: the SDK's
        // own parser, fences and rules and all. A member it requires and
        // this file lacks — `mode`, once — is a deployment refused, not a
        // test passed.
        let parsed = diverge_sdk::shared::containers::info::Document::parse(&document, false)
            .expect("the daemon reads this document");
        assert!(matches!(parsed, diverge_sdk::shared::containers::info::Document::Tool(_)), "a tool's document, and not an agent's");
        let description = frontmatter["description"].as_str().expect("the document has a description");
        assert!(description.chars().count() <= 132, "a description is at most 132 characters, and this one is {}", description.chars().count());
    }
}
