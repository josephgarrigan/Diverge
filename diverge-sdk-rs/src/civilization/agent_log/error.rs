//! An error a run answered with, as the log keeps it.

use crate::shared;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// One error the log kept: `type` is the string `error`, and the
/// error itself — the run that would not start, or the message the
/// agent refused, in the words the civilization received — is whole under
/// `error`.
///
/// The error is an arbitrary JSON value, as
/// [`shared::error::Error`] says; it is kept under its own member
/// rather than flattened so that nothing in it can be mistaken for
/// the item's own `type`.
///
/// # Repeats
///
/// 1. **One entry for a run of the same error.** An error the same as
///    the log's latest item — an error too, its `error` equal member
///    for member — is kept by counting it on that item, not as an item
///    of its own: its `count` goes up by one, and its `latest` is when
///    this one was kept.
/// 2. **Anything between ends the run.** An error after any other item
///    is an item of its own, its `count` `1`.
/// 3. **The entry's `created` is the first's**, and is what a read's
///    `created_from` and `created_to` span; `latest` is when the last
///    of them was kept, `created` itself while `count` is `1`.
/// 4. **A watch sends it again.** A read that watches, and has sent
///    the item, sends it again, whole, under the same `logs_index`,
///    each time it is counted: see
///    [`logs`](crate::civilization::endpoints::logs::list::server::response::Frame).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Error {
    /// Always `error`.
    pub r#type: ErrorType,
    /// The error, whole.
    pub error: shared::error::Error,
    /// How many times in a row the log kept it: `1` for once. See
    /// [Repeats](Self#repeats).
    pub count: u64,
    /// When the log kept it last: an RFC 3339 timestamp in UTC, as
    /// `created` is. See [Repeats](Self#repeats).
    pub latest: DateTime<Utc>,
}

/// [`Error`]'s discriminator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[derive(schemars::JsonSchema)]
pub enum ErrorType {
    #[serde(rename = "error")]
    #[default]
    Error,
}
