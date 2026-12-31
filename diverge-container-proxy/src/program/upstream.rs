//! The program's server as a client, and the errors every call
//! shares.

use diverge_sdk::container_proxy::inside::port;
use diverge_sdk::shared::error::Error;

/// The HTTP client every call dials the program's server with.
///
/// One client, so the connections it pools are shared; nothing else
/// is kept. The port is read from the environment on every call,
/// per the SDK's rule, so the number lives in one place. No timeouts
/// anywhere: an agent's `/enqueue` is held until its fate, and a
/// run's stream is as long as the loop.
pub struct Upstream {
    http: reqwest::Client,
}

impl Upstream {
    pub fn new() -> Self {
        Upstream {
            http: reqwest::Client::new(),
        }
    }

    /// The client.
    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    /// The program's server's URL for one of its paths.
    pub fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{}", port(), path)
    }
}

/// Why a call to the program's server came to nothing.
#[derive(Debug, Clone)]
pub enum Failed {
    /// The error, in the program's words or this side's.
    Error(Error),
    /// The program answered more than
    /// [`MAX_VALUE_SIZE`](diverge_sdk::MAX_VALUE_SIZE) bytes.
    TooLarge,
}

/// A response's body, read no further than
/// [`MAX_VALUE_SIZE`](diverge_sdk::MAX_VALUE_SIZE), and the failure that
/// broke it off, where one did; `None` for one over the limit, the rest
/// of which is let go unread.
pub async fn body(mut response: reqwest::Response) -> Option<(Vec<u8>, Option<reqwest::Error>)> {
    let mut body = Vec::new();
    loop {
        match response.chunk().await {
            Ok(Some(piece)) if body.len() + piece.len() > diverge_sdk::MAX_VALUE_SIZE => return None,
            Ok(Some(piece)) => body.extend_from_slice(&piece),
            Ok(None) => return Some((body, None)),
            Err(error) => return Some((body, Some(error))),
        }
    }
}

/// A non-`2xx`, as the wire's error: the body verbatim when it is
/// JSON — the program's server speaking in the protocol's one error
/// shape — and wrapped, with the status, when it is not.
///
/// A body over the limit is [`Failed::TooLarge`]; one that breaks off is
/// what came of it.
pub async fn status_error(response: reqwest::Response) -> Failed {
    let status = response.status().as_u16();
    let (body, _) = match body(response).await {
        Some(read) => read,
        None => return Failed::TooLarge,
    };
    Failed::Error(match serde_json::from_slice(&body) {
        Ok(value) => Error(value),
        Err(_) => Error(serde_json::json!({
            "kind": "program",
            "status": status,
            "error": String::from_utf8_lossy(&body),
        })),
    })
}

/// A call that never reached the program's server, as the wire's
/// error: what failed, and under it each cause, down to the first — that
/// the connection was refused, above all, by a program that does not
/// listen.
pub fn refused(error: &reqwest::Error) -> Error {
    let mut why = error.to_string();
    let mut cause = std::error::Error::source(error);
    while let Some(under) = cause {
        why.push_str(&format!(": {under}"));
        cause = under.source();
    }
    Error(serde_json::json!({
        "kind": "program",
        "error": why,
    }))
}
