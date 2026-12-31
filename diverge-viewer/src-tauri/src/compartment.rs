//! A Postgres compartment, explored: a connection to it through the
//! civilization (`postgres compartments connect`), and the page's queries
//! over it, read-only.
//!
//! The rules:
//!
//! 1. `compartment_open` connects to one compartment, as its owner, and
//!    answers the connection's number. The civilization answers the login
//!    itself; every statement is then held to [`TIMEOUT`]. A compartment
//!    the civilization does not have is made by connecting to it, so the page
//!    opens only one the list shows.
//! 2. **A query is read-only by construction**: it is sent as one batch —
//!    `BEGIN TRANSACTION READ ONLY`, the caller's text as **one**
//!    statement in the extended protocol (whose `Parse` refuses
//!    several), then `ROLLBACK` — and so nothing it does is ever kept,
//!    whatever it says. One batch is one round trip.
//! 3. **The answer** is the statement's columns, each with its type's
//!    name, and its rows as text, `null` for NULL, each value cut to
//!    [`MOST_CHARS`]; at most [`MOST_ROWS`], `truncated` when there
//!    were more; its command tag;
//!    or the database's error, with where in the text it points.
//! 4. **One query at a time** on a connection; a second waits.
//! 5. **A connection the civilization or the database ended** — the
//!    compartment deleted, a fatal error — is gone: every later query is
//!    answered so, and the page opens another if it wants one.
//! 6. `compartment_close` ends a connection; a page that starts loading
//!    ends every one.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use bytes::BytesMut;
use diverge_sdk::civilization::endpoints::postgres::compartments::Compartment;
use diverge_sdk::civilization::endpoints::postgres::compartments::connect::client::{execute, request};
use diverge_sdk::civilization::endpoints::postgres::compartments::connect::server::response::Frame;
use diverge_sdk::shared::relay::Relay;
use diverge_sdk::tauri_proxy::TauriProxy;
use diverge_sdk::wire::client::handle::Handle;
use fallible_iterator::FallibleIterator as _;
use futures_util::StreamExt as _;
use postgres_protocol::IsNull;
use postgres_protocol::message::backend::{ErrorResponseBody, Message};
use postgres_protocol::message::frontend;
use serde::Serialize;
use tauri::{AppHandle, Manager as _, State as Managed};
use tokio::sync::Mutex;

/// The most rows an answer carries: rule 3.
pub const MOST_ROWS: i32 = 1000;

/// The longest a statement runs: rule 1.
pub const TIMEOUT: &str = "60s";

/// The most characters of one value an answer carries, the rest cut and
/// marked: rule 3. What is read is still read whole; the page is spared.
pub const MOST_CHARS: usize = 100_000;

/// A value as the answer carries it: cut to [`MOST_CHARS`].
fn cut(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    match text.char_indices().nth(MOST_CHARS) {
        Some((at, _)) => format!("{}… (cut at {MOST_CHARS} characters)", &text[..at]),
        None => text.into_owned(),
    }
}

/// Every open connection, by number: the session a query takes in turn,
/// and the way to it, kept beside it so that closing never waits on a
/// query under way (rule 6).
#[derive(Default)]
pub struct Sessions {
    next: AtomicU32,
    open: Mutex<HashMap<u32, Open>>,
}

/// One open connection: its session, and the way to it.
type Open = (Arc<Mutex<Session>>, execute::Connection);

impl Sessions {
    async fn close_all(&self) {
        let open: Vec<_> = self.open.lock().await.drain().map(|(_, (_, connection))| connection).collect();
        for connection in open {
            end(&connection).await;
        }
    }
}

/// Rule 6: `Terminate`, then the session ended. A query under way sees
/// its connection end, and is answered so (rule 5).
async fn end(connection: &execute::Connection) {
    let mut buffer = BytesMut::new();
    frontend::terminate(&mut buffer);
    let _ = connection.send(&buffer).await;
    let _ = connection.close().await;
}

/// A column of an answer: its name, and its type's.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Column {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
}

/// What the database said was wrong: rule 3.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Failure {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// Where in the statement's text, counted in characters from 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

/// A query's answer: rule 3; `gone` for a connection that has ended
/// (rule 5).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Answer {
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Option<String>>>,
    pub truncated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Failure>,
    pub gone: bool,
}

/// One connection: what the database says, the way to it, what is read
/// and not yet taken, and, once gone, why.
struct Session {
    answers: execute::ExecuteStream,
    connection: execute::Connection,
    buffer: BytesMut,
    gone: Option<String>,
}

impl Session {
    /// The next whole message the database sent, or why the connection
    /// is gone.
    async fn next(&mut self) -> Result<Message, String> {
        if let Some(gone) = &self.gone {
            return Err(gone.clone());
        }
        loop {
            match Message::parse(&mut self.buffer) {
                Ok(Some(message)) => return Ok(message),
                Ok(None) => {}
                Err(error) => return Err(self.lose(format!("the database's words could not be read: {error}"))),
            }
            let why = match self.answers.next().await {
                Some(Ok(Frame::Bytes(bytes))) => {
                    self.buffer.extend_from_slice(&bytes);
                    continue;
                }
                Some(Ok(Frame::NotFound)) => "the civilization has no such compartment".to_string(),
                Some(Ok(Frame::Unauthorized)) => "this account is not authorized to connect to this compartment".to_string(),
                Some(Ok(Frame::UnauthorizedWithError(error))) => format!("this account's authorizer gave no answer: {}", error.0),
                Some(Ok(Frame::UnauthorizedWithMessage(message))) => format!("not authorized: {message}"),
                Some(Ok(Frame::Error(error))) => format!("the civilization could not connect: {}", error.0),
                Some(Err(error)) => format!("the connection failed: {error}"),
                None => "the connection ended".to_string(),
            };
            return Err(self.lose(why));
        }
    }

    /// Rule 5: the connection is gone, for `why`.
    fn lose(&mut self, why: String) -> String {
        self.gone = Some(why.clone());
        why
    }

    async fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
        if let Some(gone) = &self.gone {
            return Err(gone.clone());
        }
        match self.connection.send(bytes).await {
            Ok(()) => Ok(()),
            Err(error) => Err(self.lose(format!("the connection failed: {error}"))),
        }
    }

    /// Read until `ReadyForQuery`, failing on the database's error.
    async fn ready(&mut self) -> Result<(), String> {
        let mut failed = None;
        loop {
            match self.next().await? {
                Message::ReadyForQuery(_) => return failed.map_or(Ok(()), Err),
                Message::ErrorResponse(body) => failed = Some(failure(&body).message),
                _ => {}
            }
        }
    }
}

/// What the database said, read from its error.
fn failure(body: &ErrorResponseBody) -> Failure {
    let mut said = Failure::default();
    let mut fields = body.fields();
    while let Ok(Some(field)) = fields.next() {
        let value = String::from_utf8_lossy(field.value_bytes()).into_owned();
        match field.type_() {
            b'M' => said.message = value,
            b'D' => said.detail = Some(value),
            b'H' => said.hint = Some(value),
            b'P' => said.position = value.parse().ok(),
            b'C' => said.code = Some(value),
            _ => {}
        }
    }
    said
}

/// A type's name, by its oid, for the common ones; else the oid.
fn type_name(oid: u32) -> String {
    let name = match oid {
        16 => "bool",
        17 => "bytea",
        18 => "char",
        19 => "name",
        20 => "int8",
        21 => "int2",
        23 => "int4",
        25 => "text",
        26 => "oid",
        114 => "json",
        142 => "xml",
        700 => "float4",
        701 => "float8",
        1000 => "bool[]",
        1005 => "int2[]",
        1007 => "int4[]",
        1009 => "text[]",
        1016 => "int8[]",
        1042 => "bpchar",
        1043 => "varchar",
        1082 => "date",
        1083 => "time",
        1114 => "timestamp",
        1184 => "timestamptz",
        1186 => "interval",
        1700 => "numeric",
        2950 => "uuid",
        3802 => "jsonb",
        3807 => "jsonb[]",
        _ => return format!("oid {oid}"),
    };
    name.to_string()
}

/// Rule 2: the one batch a query is.
pub fn batch(sql: &str) -> Result<BytesMut, String> {
    let mut buffer = BytesMut::new();
    let wrote = |error: std::io::Error| format!("the query could not be written: {error}");
    frontend::query("BEGIN TRANSACTION READ ONLY", &mut buffer).map_err(wrote)?;
    frontend::parse("", sql, std::iter::empty(), &mut buffer).map_err(wrote)?;
    frontend::bind("", "", std::iter::empty(), std::iter::empty::<()>(), |(), _| Ok(IsNull::No), std::iter::once(0i16), &mut buffer)
        .map_err(|_| "the query could not be written".to_string())?;
    frontend::describe(b'P', "", &mut buffer).map_err(wrote)?;
    frontend::execute("", MOST_ROWS, &mut buffer).map_err(wrote)?;
    frontend::sync(&mut buffer);
    frontend::query("ROLLBACK", &mut buffer).map_err(wrote)?;
    Ok(buffer)
}

/// Rule 3: a batch's answer, read message by message.
#[derive(Default)]
pub struct Reading {
    answer: Answer,
    /// How many `ReadyForQuery` have come: one after `BEGIN`, one after
    /// the statement's `Sync`, one after `ROLLBACK`.
    readies: u8,
}

impl Reading {
    /// Take one message; the answer once the batch is over.
    pub fn take(&mut self, message: Message) -> Option<Answer> {
        match message {
            Message::ReadyForQuery(_) => {
                self.readies += 1;
                if self.readies == 3 {
                    return Some(std::mem::take(&mut self.answer));
                }
            }
            // Only the statement's own, between the first and the second.
            Message::RowDescription(body) if self.readies == 1 => {
                let mut fields = body.fields();
                while let Ok(Some(field)) = fields.next() {
                    self.answer.columns.push(Column { name: field.name().to_string(), kind: type_name(field.type_oid()) });
                }
            }
            Message::DataRow(body) if self.readies == 1 => {
                let buffer = body.buffer();
                let mut ranges = body.ranges();
                let mut row = Vec::new();
                while let Ok(Some(range)) = ranges.next() {
                    row.push(range.map(|range| cut(&buffer[range])));
                }
                self.answer.rows.push(row);
            }
            Message::PortalSuspended if self.readies == 1 => self.answer.truncated = true,
            Message::CommandComplete(body) if self.readies == 1 => self.answer.command = body.tag().ok().map(str::to_string),
            Message::ErrorResponse(body) => {
                // The statement's error is the one to tell; `BEGIN`'s or
                // `ROLLBACK`'s only where it has none.
                if self.readies == 1 || self.answer.error.is_none() {
                    self.answer.error = Some(failure(&body));
                }
            }
            _ => {}
        }
        None
    }
}

/// The page's number for a connection, and nothing else.
#[derive(Serialize)]
pub struct Opened {
    id: u32,
}

/// Rule 1: a connection, logged in and held to the timeout.
async fn open(handle: &Handle, compartment: Compartment, relay: Option<Relay>) -> Result<Session, String> {
    let (answers, connection) = execute::execute(handle, &request::Frame { compartment, justification: None, relay }).await.map_err(|error| error.to_string())?;
    let mut session = Session { answers, connection, buffer: BytesMut::new(), gone: None };
    let mut buffer = BytesMut::new();
    frontend::startup_message([("client_encoding", "UTF8"), ("application_name", "diverge-viewer")], &mut buffer).map_err(|error| error.to_string())?;
    session.send(&buffer).await?;
    session.ready().await?;
    buffer.clear();
    frontend::query(&format!("SET statement_timeout = '{TIMEOUT}'"), &mut buffer).map_err(|error| error.to_string())?;
    session.send(&buffer).await?;
    session.ready().await?;
    Ok(session)
}

/// Rules 2, 3 and 5: one query on a connection, and its answer.
async fn query(session: &mut Session, sql: &str) -> Result<Answer, String> {
    let gone = |why: String| Answer { error: Some(Failure { message: why, ..Failure::default() }), gone: true, ..Answer::default() };
    if let Err(why) = session.send(&batch(sql)?).await {
        return Ok(gone(why));
    }
    let mut reading = Reading::default();
    loop {
        match session.next().await {
            Ok(message) => {
                if let Some(answer) = reading.take(message) {
                    return Ok(answer);
                }
            }
            Err(why) => return Ok(gone(why)),
        }
    }
}

/// Rule 1.
#[tauri::command]
pub async fn compartment_open(app: AppHandle, sessions: Managed<'_, Sessions>, compartment: Compartment, relay: Option<Relay>) -> Result<Opened, String> {
    let handle = app.state::<TauriProxy>().link().handle().await.map_err(|refusal| format!("{refusal:?}"))?;
    let session = open(&handle, compartment, relay).await?;
    let id = sessions.next.fetch_add(1, Ordering::Relaxed);
    let connection = session.connection.clone();
    sessions.open.lock().await.insert(id, (Arc::new(Mutex::new(session)), connection));
    Ok(Opened { id })
}

/// Rules 2 to 5.
#[tauri::command]
pub async fn compartment_query(sessions: Managed<'_, Sessions>, id: u32, sql: String) -> Result<Answer, String> {
    let session = sessions.open.lock().await.get(&id).map(|(session, _)| Arc::clone(session)).ok_or("no such connection")?;
    let mut session = session.lock().await;
    query(&mut session, &sql).await
}

/// Rule 6.
#[tauri::command]
pub async fn compartment_close(sessions: Managed<'_, Sessions>, id: u32) -> Result<(), String> {
    let open = sessions.open.lock().await.remove(&id);
    if let Some((_, connection)) = open {
        end(&connection).await;
    }
    Ok(())
}

/// Rule 6: a page that starts loading ends every connection.
pub async fn page_loading(app: &AppHandle) {
    app.state::<Sessions>().close_all().await;
}

#[cfg(test)]
mod tests {
    use bytes::BufMut as _;

    use super::*;

    /// Against the civilization the root's viewer settings name, as their
    /// default account: `COMPARTMENT` (JSON) and `SQL` from the
    /// environment, the query run twice on one connection and each
    /// timed. `cargo test -p diverge-viewer live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        tauri::async_runtime::block_on(async {
            let root = crate::config::root(None).await.expect("the root");
            let config = crate::config::load(&root).await.expect("the settings");
            let selected = crate::config::select(&config, None, None).expect("the civilization");
            let identities = diverge_sdk::identities::Identities::open(&root).await.expect("the identities");
            let name = diverge_sdk::identities::Name { issuer: selected.account.issuer, subject: selected.account.subject };
            let presenter = Arc::new(diverge_sdk::identities::Presenter::new(identities, name).expecting(selected.civilization.identity));
            let proxy = TauriProxy::new(selected.civilization.address, presenter, config.redial);
            let handle = proxy.link().handle().await.expect("the civilization");
            let compartment: Compartment = serde_json::from_str(&std::env::var("COMPARTMENT").expect("COMPARTMENT")).expect("a compartment");
            let sql = std::env::var("SQL").expect("SQL");
            let began = std::time::Instant::now();
            let mut session = open(&handle, compartment, None).await.expect("open");
            eprintln!("open: {:?}", began.elapsed());
            for run in 1..=3 {
                let began = std::time::Instant::now();
                let answer = query(&mut session, &sql).await.expect("a query");
                eprintln!("run {run}: {:?} — {} rows, {:?}, error {:?}, gone {}", began.elapsed(), answer.rows.len(), answer.command, answer.error.map(|e| e.message), answer.gone);
            }
        });
    }

    /// One backend message: its tag, its length, its body.
    fn message(tag: u8, body: &[u8]) -> Message {
        let mut bytes = BytesMut::new();
        bytes.put_u8(tag);
        bytes.put_i32(body.len() as i32 + 4);
        bytes.put_slice(body);
        Message::parse(&mut bytes).expect("a message").expect("whole")
    }

    fn ready() -> Message {
        message(b'Z', b"I")
    }

    fn cstr(out: &mut Vec<u8>, text: &str) {
        out.extend_from_slice(text.as_bytes());
        out.push(0);
    }

    fn row_description(fields: &[(&str, u32)]) -> Message {
        let mut body = (fields.len() as i16).to_be_bytes().to_vec();
        for (name, oid) in fields {
            cstr(&mut body, name);
            body.extend_from_slice(&0i32.to_be_bytes()); // table
            body.extend_from_slice(&0i16.to_be_bytes()); // column
            body.extend_from_slice(&oid.to_be_bytes());
            body.extend_from_slice(&(-1i16).to_be_bytes()); // size
            body.extend_from_slice(&(-1i32).to_be_bytes()); // modifier
            body.extend_from_slice(&0i16.to_be_bytes()); // format
        }
        message(b'T', &body)
    }

    fn data_row(values: &[Option<&str>]) -> Message {
        let mut body = (values.len() as i16).to_be_bytes().to_vec();
        for value in values {
            match value {
                Some(value) => {
                    body.extend_from_slice(&(value.len() as i32).to_be_bytes());
                    body.extend_from_slice(value.as_bytes());
                }
                None => body.extend_from_slice(&(-1i32).to_be_bytes()),
            }
        }
        message(b'D', &body)
    }

    fn command(tag: &str) -> Message {
        let mut body = Vec::new();
        cstr(&mut body, tag);
        message(b'C', &body)
    }

    fn error(fields: &[(u8, &str)]) -> Message {
        let mut body = Vec::new();
        for (kind, value) in fields {
            body.push(*kind);
            cstr(&mut body, value);
        }
        body.push(0);
        message(b'E', &body)
    }

    fn read(messages: Vec<Message>) -> Option<Answer> {
        let mut reading = Reading::default();
        messages.into_iter().find_map(|message| reading.take(message))
    }

    #[test]
    fn a_statements_columns_rows_and_tag_are_its_answer() {
        let answer = read(vec![
            command("BEGIN"),
            ready(),
            message(b'1', b""),
            message(b'2', b""),
            row_description(&[("users_id", 23), ("users_name", 25)]),
            data_row(&[Some("1"), None]),
            data_row(&[Some("2"), Some("Fred")]),
            command("SELECT 2"),
            ready(),
            command("ROLLBACK"),
            ready(),
        ])
        .expect("an answer");
        assert_eq!(answer.columns, vec![Column { name: "users_id".into(), kind: "int4".into() }, Column { name: "users_name".into(), kind: "text".into() }]);
        assert_eq!(answer.rows, vec![vec![Some("1".into()), None], vec![Some("2".into()), Some("Fred".into())]]);
        assert_eq!(answer.command.as_deref(), Some("SELECT 2"));
        assert!(!answer.truncated && answer.error.is_none() && !answer.gone);
    }

    #[test]
    fn a_long_value_is_cut_and_marked() {
        let long = "x".repeat(MOST_CHARS + 5);
        let answer = read(vec![command("BEGIN"), ready(), row_description(&[("v", 25)]), data_row(&[Some(&long)]), command("SELECT 1"), ready(), command("ROLLBACK"), ready()]).expect("an answer");
        let value = answer.rows[0][0].as_deref().expect("a value");
        assert!(value.starts_with(&"x".repeat(MOST_CHARS)) && value.ends_with("(cut at 100000 characters)"));
        assert_eq!(cut(b"short"), "short");
    }

    #[test]
    fn more_rows_than_the_most_is_truncated() {
        let answer = read(vec![command("BEGIN"), ready(), row_description(&[("n", 20)]), data_row(&[Some("1")]), message(b's', b""), ready(), command("ROLLBACK"), ready()]).expect("an answer");
        assert!(answer.truncated);
        assert_eq!(answer.command, None);
    }

    #[test]
    fn the_statements_error_is_told_with_where_it_points() {
        let answer = read(vec![
            command("BEGIN"),
            ready(),
            error(&[(b'S', "ERROR"), (b'C', "25006"), (b'M', "cannot execute DELETE in a read-only transaction"), (b'P', "1")]),
            message(b'Z', b"E"),
            command("ROLLBACK"),
            ready(),
        ])
        .expect("an answer");
        let error = answer.error.expect("an error");
        assert_eq!(error.message, "cannot execute DELETE in a read-only transaction");
        assert_eq!(error.code.as_deref(), Some("25006"));
        assert_eq!(error.position, Some(1));
    }

    #[test]
    fn no_answer_before_the_rollback_is_done() {
        assert!(read(vec![command("BEGIN"), ready(), command("SELECT 0"), ready()]).is_none());
    }

    #[test]
    fn a_query_is_begun_read_only_parsed_as_one_statement_and_rolled_back() {
        let bytes = batch("SELECT 1").expect("written");
        // Query 'BEGIN TRANSACTION READ ONLY' first, Query 'ROLLBACK' last.
        assert_eq!(bytes[0], b'Q');
        assert!(bytes.windows(27).any(|window| window == b"BEGIN TRANSACTION READ ONLY"));
        let parse = bytes.iter().position(|byte| *byte == b'P').expect("a Parse");
        assert!(bytes[parse..].windows(8).any(|window| window == b"SELECT 1"));
        assert!(bytes.ends_with(b"ROLLBACK\0"));
        let rollback = bytes.len() - b"ROLLBACK\0".len() - 5;
        assert_eq!(bytes[rollback], b'Q');
    }
}
