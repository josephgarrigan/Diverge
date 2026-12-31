//! Whether a request is authorized: `POST /authorizer`.

use diverge_sdk::shared::containers::authorizer::PATH;
use diverge_sdk::shared::containers::authorizer::request::Request;
use diverge_sdk::shared::containers::authorizer::response::Answer;
use diverge_sdk::shared::error::Error;
use reqwest::header::CONTENT_TYPE;

use super::{Failed, Upstream, body, refused, status_error};

/// Put `request` to the program's server. A `2xx` whose body is an
/// [`Answer`] is the answer; every other status, a body that is none,
/// and a server that cannot be reached are the error, the program's own
/// words where it had any. Nothing is retried, and nothing limits how
/// long the program takes.
pub async fn authorize(upstream: &Upstream, request: &Request) -> Result<Answer, Failed> {
    let asked = serde_json::to_vec(request).map_err(|error| failed(format!("the request did not serialize: {error}")))?;
    let response = upstream
        .http()
        .post(upstream.url(PATH))
        .header(CONTENT_TYPE, "application/json")
        .body(asked)
        .send()
        .await
        .map_err(|error| Failed::Error(refused(&error)))?;
    if !response.status().is_success() {
        return Err(status_error(response).await);
    }
    let body = match body(response).await {
        None => return Err(Failed::TooLarge),
        Some((_, Some(error))) => return Err(Failed::Error(refused(&error))),
        Some((body, None)) => body,
    };
    serde_json::from_slice::<Answer>(&body).map_err(|error| failed(format!("the authorizer's answer did not parse: {error}")))
}

/// Why there is no answer, in the shape the program's other calls fail in.
fn failed(error: String) -> Failed {
    Failed::Error(Error(serde_json::json!({ "kind": "program", "error": error })))
}
