//! The arguments, the template, which record of it the container is,
//! and the image, told to the program's server once: `POST /register`.

use diverge_sdk::container_proxy::inside::register::request::Request;
use diverge_sdk::civilization::endpoints::postgres::compartments::Kind;
use diverge_sdk::shared::containers::request::{Image, Which};
use diverge_sdk::shared::error::Error;
use reqwest::header::CONTENT_TYPE;
use serde_json::Value;

use super::{Failed, Upstream, refused, status_error};

/// Register `arguments`, `template`, the id of the template the
/// container is made from, `which`, the record of that template the
/// container is, `image`, the image it runs as the
/// server's begin carried it, and `kind`, what kind of container it
/// is, with the program's server. A `2xx` is the five held for the
/// container's life, whatever its body, which is not read; a non-`2xx` is
/// the image refusing them, in its own words, and a server that cannot be
/// reached is the refusal too.
pub async fn register(upstream: &Upstream, arguments: Value, template: String, which: Which, image: Image, kind: Kind) -> Result<(), Failed> {
    let body = serde_json::to_vec(&Request { arguments, template, which, image, kind }).map_err(|error| {
        Failed::Error(Error(serde_json::json!({
            "kind": "program",
            "error": format!("the arguments did not serialize: {error}"),
        })))
    })?;
    let response = upstream
        .http()
        .post(upstream.url("/register"))
        .header(CONTENT_TYPE, "application/json")
        .body(body)
        .send()
        .await;
    match response {
        Err(error) => Err(Failed::Error(refused(&error))),
        Ok(response) if !response.status().is_success() => Err(status_error(response).await),
        Ok(_) => Ok(()),
    }
}
