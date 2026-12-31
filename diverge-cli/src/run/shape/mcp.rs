//! An agent's connect, one MCP exchange through it, and the disconnect.

use std::fmt::Display;

use diverge_sdk::civilization::endpoints::agents::connect::client::{execute as agent_execute, request as agent_request};
use diverge_sdk::wire::client::handle::Handle;
use serde::Serialize;

use super::Answer;
use crate::run::{Emitter, Error};

/// What an agents connect leaf prints, one line: the connect's own answer when
/// the civilization refuses it, or the exchange's result as the MCP result's
/// own JSON, bare — untagged, so the line is the one or the other as
/// it is.
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(untagged)]
pub enum Line<T> {
    /// The connect refused: see [`Answer`].
    Answer(Answer),
    /// The exchange's result.
    Result(T),
}

/// The agent connected to, the one `exchange` put through the scope as
/// it, its result printed as a [`Line`], and the scope disconnected and
/// waited to its end. A connect the civilization refuses — no such
/// agent, unauthorized, or its own error — is printed as the answer it is,
/// and the run ends there. Which exchange, and with what, is the leaf's:
/// the shape holds the scope around it.
pub async fn agent<F, T, E>(
    handle: &Handle,
    connect: &agent_request::Frame,
    exchange: F,
    emitter: &mut Emitter,
) -> Result<(), Error>
where
    F: AsyncFnOnce(&agent_execute::ExecuteHandle) -> Result<T, E>,
    T: Serialize,
    E: Display,
{
    let agent = match agent_execute::execute(handle, connect).await {
        Ok(agent) => agent,
        Err(agent_execute::ExecuteError::NotFound) => {
            return emit(emitter, Line::<T>::Answer(Answer::NotFound)).await;
        }
        Err(agent_execute::ExecuteError::Unauthorized) => {
            return emit(emitter, Line::<T>::Answer(Answer::Unauthorized)).await;
        }
        Err(agent_execute::ExecuteError::UnauthorizedWithError(error)) => {
            return emit(emitter, Line::<T>::Answer(Answer::UnauthorizedWithError(error))).await;
        }
        Err(agent_execute::ExecuteError::UnauthorizedWithMessage(message)) => {
            return emit(emitter, Line::<T>::Answer(Answer::UnauthorizedWithMessage(message))).await;
        }
        Err(agent_execute::ExecuteError::Civilization(error)) => {
            return emit(emitter, Line::<T>::Answer(Answer::Error(error))).await;
        }
        Err(agent_execute::ExecuteError::Closed | agent_execute::ExecuteError::Send(_)) => return Err(Error::Rejected),
        Err(error) => return Err(Error::Exchange(error.to_string())),
    };
    let outcome = exchange(&agent).await;
    let _ = agent.disconnect().await;
    agent.wait().await;
    let result = outcome.map_err(|error| Error::Exchange(error.to_string()))?;
    emit(emitter, Line::Result(result)).await
}

/// One line printed.
async fn emit<T: Serialize>(emitter: &mut Emitter, line: Line<T>) -> Result<(), Error> {
    emitter.emit(&line).await.map(|_| ())
}
