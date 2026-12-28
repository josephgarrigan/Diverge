//! A command's stream, printed: as JSON lines, or raw.

use bytes::Bytes;
use diverge_sdk::civilization::client::stream::StreamError;
use futures_util::{Stream, StreamExt as _};
use serde::Serialize;

use super::exchange;
use crate::run::{Emitter, Error};

/// What one answer of an exec says, whichever family's it is.
pub enum Said {
    /// Bytes the command wrote to its stdout.
    Stdout(Bytes),
    /// Bytes it wrote to its stderr.
    Stderr(Bytes),
    /// It exited, with this code.
    Exited(i32),
    /// A signal ended it.
    Signaled(i32),
    /// Not found, forbidden, or an error: no command output.
    Refused,
}

/// Print an exec's answers.
///
/// The rules:
///
/// 1. Without `raw`, every answer is one JSON line, as every leaf
///    prints, its bytes in base64.
/// 2. With `raw`, stdout's bytes go to this command's stdout and
///    stderr's to its stderr, as they come; an answer that is no output
///    — not found, forbidden, an error — is its JSON line on stderr.
///    The command then exits with the command's code: its own, `128`
///    and the signal for a signal, `1` for anything else.
pub async fn exec<F, E, S>(mut answers: S, raw: bool, emitter: &mut Emitter, said: fn(&F) -> Said) -> Result<(), Error>
where
    F: Serialize,
    E: std::fmt::Display,
    S: Stream<Item = Result<F, StreamError<E>>> + Unpin,
{
    let mut code = 1;
    while let Some(item) = answers.next().await {
        let answer = item.map_err(exchange::stream)?;
        // Rule 1.
        if !raw {
            emitter.emit(&answer).await?;
            continue;
        }
        // Rule 2.
        match said(&answer) {
            Said::Stdout(bytes) => emitter.raw_out(&bytes).await.map_err(|error| Error::Exchange(error.to_string()))?,
            Said::Stderr(bytes) => emitter.raw_err(&bytes).await.map_err(|error| Error::Exchange(error.to_string()))?,
            Said::Exited(exited) => code = exited,
            Said::Signaled(signal) => code = 128 + signal,
            Said::Refused => {
                let line = serde_json::to_string(&answer).unwrap_or_default();
                emitter.raw_err(format!("{line}\n").as_bytes()).await.map_err(|error| Error::Exchange(error.to_string()))?;
            }
        }
    }
    // The streams flushed, and the exit: the process's own, here and
    // now, or the code kept. See [`Emitter::exit`].
    if raw {
        emitter.exit(code).await;
    }
    Ok(())
}
