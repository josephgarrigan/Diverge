//! One SQL command over a Postgres connection: what this end writes,
//! and what the database says, read.
//!
//! The connection is the civilization's
//! [`compartments::connect`](diverge_sdk::civilization::endpoints::postgres::compartments::connect):
//! the PostgreSQL frontend and backend protocol, version 3, as bytes.
//! This is the little of it one command needs. The rules:
//!
//! 1. **This end opens with a startup message**, naming no user and no
//!    database — the civilization reads neither — and `client_encoding` as
//!    `UTF8`.
//! 2. **The command goes as one simple `Query`**, so everything comes
//!    back as text, and several statements in one command are run in
//!    order, each with its own rows and its own completion.
//! 3. **A backend message is a byte of kind, a length that counts
//!    itself, and its body.** [`Reader`] is handed bytes as they come,
//!    cut anywhere, and yields each message whole.
//! 4. **What is read for** is a [`Message`]: the columns of the rows
//!    to come, a row, a statement's completion, an error, a notice,
//!    and the database ready for the next command. Every other kind —
//!    the handshake's parameters and key, a notification — is
//!    [`Message::Other`], and means nothing here.

use bytes::{Buf as _, BytesMut};
use serde_json::{Map, Value};

/// The startup message: rule 1.
pub fn startup() -> Vec<u8> {
    let mut body = Vec::new();
    // Protocol 3.0.
    body.extend_from_slice(&196_608i32.to_be_bytes());
    body.extend_from_slice(b"client_encoding\0UTF8\0\0");
    framed(None, &body)
}

/// One simple `Query` of `sql`: rule 2.
pub fn query(sql: &str) -> Vec<u8> {
    let mut body = Vec::with_capacity(sql.len() + 1);
    body.extend_from_slice(sql.as_bytes());
    body.push(0);
    framed(Some(b'Q'), &body)
}

/// `Terminate`: this end is done with the session.
pub fn terminate() -> Vec<u8> {
    framed(Some(b'X'), &[])
}

/// A frontend message: its kind, where it has one, the length that
/// counts itself and the body, and the body.
fn framed(kind: Option<u8>, body: &[u8]) -> Vec<u8> {
    let mut message = Vec::with_capacity(body.len() + 5);
    message.extend(kind);
    message.extend_from_slice(&i32::try_from(body.len() + 4).unwrap_or(i32::MAX).to_be_bytes());
    message.extend_from_slice(body);
    message
}

/// What the database said that one command is read for: rule 4.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// `RowDescription`: the names of the columns of the rows to come,
    /// in order.
    Columns(Vec<String>),
    /// `DataRow`: one value per column, as text; `None` for a null.
    Row(Vec<Option<String>>),
    /// `CommandComplete`: a statement is done, with its tag — `SELECT
    /// 3`, `INSERT 0 1`. An `EmptyQueryResponse` is one with no tag.
    Done(String),
    /// `ErrorResponse`: its fields, by name.
    Error(Map<String, Value>),
    /// `NoticeResponse`: its fields, by name.
    Notice(Map<String, Value>),
    /// `ReadyForQuery`: the database waits for the next command.
    Ready,
    /// Any other message.
    Other,
}

/// The backend's messages, out of its bytes: rule 3.
#[derive(Debug, Default)]
pub struct Reader {
    buffer: BytesMut,
}

impl Reader {
    /// More of what the database said, cut wherever it was cut.
    pub fn push(&mut self, bytes: &[u8]) {
        self.buffer.extend_from_slice(bytes);
    }

    /// The next whole message, or `None` until more bytes complete
    /// one. A length that could not be one is the end of the reading:
    /// nothing after it can be told apart.
    pub fn next(&mut self) -> Option<Message> {
        if self.buffer.len() < 5 {
            return None;
        }
        let kind = self.buffer[0];
        let length = i32::from_be_bytes([self.buffer[1], self.buffer[2], self.buffer[3], self.buffer[4]]);
        let length = usize::try_from(length).ok().filter(|length| *length >= 4)?;
        if self.buffer.len() < length + 1 {
            return None;
        }
        self.buffer.advance(5);
        let body = self.buffer.split_to(length - 4);
        Some(match kind {
            b'T' => Message::Columns(columns(&body)),
            b'D' => Message::Row(row(&body)),
            b'C' => Message::Done(text(&body).0),
            b'I' => Message::Done(String::new()),
            b'E' => Message::Error(fields(&body)),
            b'N' => Message::Notice(fields(&body)),
            b'Z' => Message::Ready,
            _ => Message::Other,
        })
    }
}

/// A NUL-terminated string at the head of `bytes`, and what follows
/// it. One that is not ended is all of them.
fn text(bytes: &[u8]) -> (String, &[u8]) {
    match bytes.iter().position(|byte| *byte == 0) {
        Some(end) => (String::from_utf8_lossy(&bytes[..end]).into_owned(), &bytes[end + 1..]),
        None => (String::from_utf8_lossy(bytes).into_owned(), &[]),
    }
}

/// A `RowDescription`'s column names: a count, then per column its
/// name and eighteen bytes that say what it is, which text needs none
/// of.
fn columns(body: &[u8]) -> Vec<String> {
    let Some((count, mut rest)) = body.split_at_checked(2) else {
        return Vec::new();
    };
    let count = usize::from(u16::from_be_bytes([count[0], count[1]]));
    let mut names = Vec::with_capacity(count);
    for _ in 0..count {
        let (name, after) = text(rest);
        names.push(name);
        rest = after.get(18..).unwrap_or(&[]);
    }
    names
}

/// A `DataRow`'s values: a count, then per value a length — `-1` for
/// a null — and that many bytes.
fn row(body: &[u8]) -> Vec<Option<String>> {
    let Some((count, mut rest)) = body.split_at_checked(2) else {
        return Vec::new();
    };
    let count = usize::from(u16::from_be_bytes([count[0], count[1]]));
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        let Some((length, after)) = rest.split_at_checked(4) else {
            break;
        };
        let length = i32::from_be_bytes([length[0], length[1], length[2], length[3]]);
        let Ok(length) = usize::try_from(length) else {
            values.push(None);
            rest = after;
            continue;
        };
        let Some((value, after)) = after.split_at_checked(length) else {
            break;
        };
        values.push(Some(String::from_utf8_lossy(value).into_owned()));
        rest = after;
    }
    values
}

/// An error's or a notice's fields: a byte of which, then its text,
/// until a zero byte. Each is named as Postgres names it, in snake
/// case; one this does not know is kept under its byte.
fn fields(body: &[u8]) -> Map<String, Value> {
    let mut named = Map::new();
    let mut rest = body;
    while let Some((&which, after)) = rest.split_first() {
        if which == 0 {
            break;
        }
        let (value, after) = text(after);
        let name = match which {
            b'S' => "severity",
            // The severity again, never translated: the same word.
            b'V' => {
                rest = after;
                continue;
            }
            b'C' => "code",
            b'M' => "message",
            b'D' => "detail",
            b'H' => "hint",
            b'P' => "position",
            b'W' => "where",
            b's' => "schema",
            b't' => "table",
            b'c' => "column",
            b'd' => "data_type",
            b'n' => "constraint",
            // Where in the server's source it was raised: nothing a
            // caller acts on.
            b'F' | b'L' | b'R' | b'p' | b'q' => {
                rest = after;
                continue;
            }
            _ => {
                named.insert(char::from(which).to_string(), Value::String(value));
                rest = after;
                continue;
            }
        };
        named.insert(name.to_string(), Value::String(value));
        rest = after;
    }
    named
}
