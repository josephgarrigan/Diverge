//! `diverge run postgres compartments connect`: one SQL command run in a
//! compartment, over the connection
//! [`connect`](diverge_sdk::civilization::endpoints::postgres::compartments::connect)
//! states.

use clap::Args;
use diverge_sdk::civilization::endpoints::postgres::compartments::connect::{client::execute, client::request, server::response};
use futures_util::StreamExt as _;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::run::shape::sql::{self, Message, Reader};
use crate::run::{Below, Emitter, Error, Target, body, request_schema, response_schema, shape};

/// One SQL command run in a compartment.
#[derive(Debug, Clone, PartialEq, Eq, Args)]
#[command(subcommand_negates_reqs = true, args_conflicts_with_subcommands = true)]
pub struct Arguments {
    /// What the request carries, as a JSON object: see [`request::Frame`] —
    /// which compartment; among its members, `justification` says why the
    /// command is being run, and `relay` has another civilization serve it.
    #[arg(value_name = "BODY")]
    pub body: Option<String>,
    /// The SQL to run, as the compartment's role: one command, or
    /// several separated by `;`, run in order. Everything it returns is
    /// printed, and then this command ends.
    #[arg(long, value_name = "SQL", required = true)]
    pub sql: Option<String>,
    /// What is beneath the request: `request-schema`, the JSON Schema
    /// of the body it takes, or `response-schema`, the JSON Schema of
    /// every line it prints — printed in place of putting any request.
    #[command(subcommand)]
    pub below: Option<Below>,
}

/// One line this command prints. Externally tagged, snake case.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[schemars(rename = "PostgresCompartmentsConnectLine")]
#[serde(rename_all = "snake_case")]
pub enum Line {
    /// One row a statement returned: each column's name over its value
    /// as text, `null` for a null. Two columns of one name are one
    /// member, the later's value.
    Row(Map<String, Value>),
    /// A statement is done: its tag, as Postgres words it — `SELECT 3`,
    /// `INSERT 0 1`, `CREATE TABLE` — and empty for an empty command.
    Done(String),
    /// A notice the database raised: its fields, by name.
    Notice(Map<String, Value>),
    /// An error. The database's has `severity`, `code` — its SQLSTATE —
    /// and `message` among its fields, and ends the command it was
    /// raised in; the civilization's own is the error it answered with, and
    /// there was no connection.
    Error(Value),
    /// What the compartment would be of is not there, and it is on no
    /// record.
    NotFound,
    /// The account's authorizer refused the connection.
    Unauthorized,
    /// The account's authorizer gave no answer, and why.
    UnauthorizedWithError(Value),
    /// The account's authorizer refused the connection, and what it said.
    UnauthorizedWithMessage(String),
}

/// The connection opened, the command run, and what it returned
/// printed, a line each. The rules:
///
/// 1. The startup message is sent, and what the database says is read
///    until it is ready.
/// 2. Ready the first time, the command is sent as one simple query.
/// 3. Every row is a `row`, named by the columns the database said
///    before it; every statement done a `done`; a notice a `notice`;
///    an error an `error`, wherever it comes.
/// 4. Ready again, the command is over: the session is ended and the
///    connection closed, and this command ends.
/// 5. An answer that is no bytes — not found, unauthorized, the civilization's
///    error — is its own line, and the scope's finish ends this
///    command, as it does wherever it comes.
pub async fn run(arguments: Arguments, target: &Target<'_>, emitter: &mut Emitter) -> Result<(), Error> {
    match arguments.below {
        Some(Below::RequestSchema(_)) => {
            return request_schema::<request::Frame>("diverge run postgres compartments connect", emitter).await;
        }
        Some(Below::ResponseSchema(_)) => {
            return response_schema::<Line>("diverge run postgres compartments connect", emitter).await;
        }
        None => {}
    }
    let request: request::Frame = body(arguments.body.as_deref())?;
    let command = arguments.sql.unwrap_or_default();
    let handle = target.dial().await?;
    let (mut answers, connection) = execute::execute(&handle, &request).await.map_err(shape::exchange::open)?;
    let sent = |error: diverge_sdk::wire::client::handle::SendError| Error::Exchange(error.to_string());
    // Rule 1.
    connection.send(&sql::startup()).await.map_err(sent)?;
    let mut reader = Reader::default();
    let mut columns: Vec<String> = Vec::new();
    let mut asked = false;
    while let Some(item) = answers.next().await {
        let bytes = match item.map_err(shape::exchange::stream)? {
            response::Frame::Bytes(bytes) => bytes,
            // Rule 5.
            response::Frame::NotFound => {
                emitter.emit(&Line::NotFound).await?;
                continue;
            }
            response::Frame::Unauthorized => {
                emitter.emit(&Line::Unauthorized).await?;
                continue;
            }
            response::Frame::UnauthorizedWithError(error) => {
                emitter.emit(&Line::UnauthorizedWithError(serde_json::to_value(&error).map_err(Error::Json)?)).await?;
                continue;
            }
            response::Frame::UnauthorizedWithMessage(message) => {
                emitter.emit(&Line::UnauthorizedWithMessage(message)).await?;
                continue;
            }
            response::Frame::Error(error) => {
                emitter.emit(&Line::Error(serde_json::to_value(&error).map_err(Error::Json)?)).await?;
                continue;
            }
        };
        reader.push(&bytes);
        while let Some(message) = reader.next() {
            match message {
                // Rule 3.
                Message::Columns(names) => columns = names,
                Message::Row(values) => {
                    let mut row = Map::new();
                    for (at, value) in values.into_iter().enumerate() {
                        let name = columns.get(at).cloned().unwrap_or_else(|| at.to_string());
                        row.insert(name, value.map_or(Value::Null, Value::String));
                    }
                    emitter.emit(&Line::Row(row)).await?;
                }
                Message::Done(tag) => {
                    emitter.emit(&Line::Done(tag)).await?;
                }
                Message::Notice(fields) => {
                    emitter.emit(&Line::Notice(fields)).await?;
                }
                Message::Error(fields) => {
                    emitter.emit(&Line::Error(Value::Object(fields))).await?;
                }
                // Rule 2.
                Message::Ready if !asked => {
                    asked = true;
                    connection.send(&sql::query(&command)).await.map_err(sent)?;
                }
                // Rule 4.
                Message::Ready => {
                    let _ = connection.send(&sql::terminate()).await;
                    let _ = connection.close().await;
                    return Ok(());
                }
                Message::Other => {}
            }
        }
    }
    Ok(())
}
