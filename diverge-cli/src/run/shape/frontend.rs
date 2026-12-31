//! A frontend request, its body this command's stdin and its answer
//! this command's output.

use bytes::Bytes;
use diverge_sdk::civilization::client::stream::StreamError;
use futures_util::{Stream, StreamExt as _};
use serde::Serialize;
use std::future::Future;
use tokio::io::AsyncReadExt as _;

use super::exchange;
use crate::run::{Emitter, Error};

/// What one answer of a frontend request says, whichever family's it is.
pub enum Said {
    /// The response's head.
    Head,
    /// A piece of the response's body.
    Body(Bytes),
    /// Not found, unauthorized, no frontend, or an error.
    Refused,
}

/// The most this command reads of its stdin at once, which is the most
/// one `Body` carries: one frame, [`CHUNK_SIZE`](diverge_sdk::CHUNK_SIZE).
const READ: usize = diverge_sdk::CHUNK_SIZE;

/// Send a frontend request from this command.
///
/// The rules:
///
/// 1. What this command reads on its stdin is the request's body, each
///    piece once the last is taken; its stdin ending is `End`.
/// 2. The response's head is one JSON line on stderr; the body goes to
///    stdout as it comes, raw. An answer that is no response — not
///    found, unauthorized, no frontend, an error — is its JSON line on
///    stderr.
/// 3. This command exits `0` when the answer was a response that ended
///    whole, and `1` otherwise: an end with no answer at all is the
///    container stopped before it answered, a failure said as one.
pub async fn frontend<F, E, S, B, BF, N, NF>(mut answers: S, body: B, end: N, emitter: &mut Emitter, said: fn(&F) -> Said) -> Result<(), Error>
where
    F: Serialize,
    E: std::fmt::Display,
    S: Stream<Item = Result<F, StreamError<E>>> + Unpin,
    B: Fn(Vec<u8>) -> BF + Send + 'static,
    BF: Future<Output = bool> + Send,
    N: FnOnce() -> NF + Send + 'static,
    NF: Future<Output = ()> + Send,
{
    // Rule 1.
    let mut input = emitter.input();
    let feeding = tokio::spawn(async move {
        let mut buffer = vec![0u8; READ];
        loop {
            match input.read(&mut buffer).await {
                Ok(0) | Err(_) => {
                    end().await;
                    return;
                }
                Ok(read) => {
                    if !body(buffer[..read].to_vec()).await {
                        return;
                    }
                }
            }
        }
    });
    let mut code = None;
    let mut answered = false;
    let ended = async {
        while let Some(item) = answers.next().await {
            let answer = item.map_err(|error| exchange::broken(error, answered))?;
            answered = true;
            // Rule 2.
            match said(&answer) {
                Said::Head => {
                    let line = serde_json::to_string(&answer).unwrap_or_default();
                    emitter.raw_err(format!("{line}\n").as_bytes()).await.map_err(|error| Error::Exchange(error.to_string()))?;
                    code = Some(0);
                }
                Said::Body(bytes) => {
                    emitter.raw_out(&bytes).await.map_err(|error| Error::Exchange(error.to_string()))?;
                    emitter.raw_flush().await.map_err(|error| Error::Exchange(error.to_string()))?;
                }
                Said::Refused => {
                    let line = serde_json::to_string(&answer).unwrap_or_default();
                    emitter.raw_err(format!("{line}\n").as_bytes()).await.map_err(|error| Error::Exchange(error.to_string()))?;
                    code = Some(1);
                }
            }
        }
        Ok::<(), Error>(())
    }
    .await;
    feeding.abort();
    ended?;
    let Some(code) = code else {
        return Err(Error::Exchange("the container stopped before it answered".to_string()));
    };
    // Rule 3: the streams flushed, and the exit: the process's own,
    // here and now, or the code kept. See [`Emitter::exit`].
    emitter.exit(code).await;
    Ok(())
}
