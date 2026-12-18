//! Errors surfaced on the `agy` chunk stream.

use serde_json::Value;

use crate::response::ResultPayload;

#[derive(Debug)]
pub enum Error {
    Parse(serde_json::Error),
    Result(ResultPayload),
    UnexpectedExit(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Parse(error) => write!(f, "agy stdout line did not parse: {error}"),
            Error::Result(result) => match &result.error {
                Some(error) => write!(f, "agy run ended with {}: {error}", result.status),
                None => write!(f, "agy run ended with {}", result.status),
            },
            Error::UnexpectedExit(msg) => write!(f, "agy exited unexpectedly: {msg}"),
        }
    }
}

impl Error {
    pub fn message(&self) -> Value {
        match self {
            Error::Parse(error) => serde_json::json!({
                "kind": "parse",
                "error": error.to_string(),
            }),
            Error::Result(result) => serde_json::json!({
                "kind": "result",
                "status": result.status,
                "error": result.error,
            }),
            Error::UnexpectedExit(msg) => serde_json::json!({
                "kind": "process",
                "error": msg,
            }),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Parse(error) => Some(error),
            Error::Result(_) | Error::UnexpectedExit(_) => None,
        }
    }
}
