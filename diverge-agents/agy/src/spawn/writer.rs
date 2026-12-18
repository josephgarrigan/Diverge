//! Stdin writer lock and pending-turn tracking for graceful `agy` shutdown.

use tokio::process::ChildStdin;
use tokio::sync::Mutex;

/// Active stdin pipe to `agy` alongside the number of uncompleted user turns.
///
/// `agy --input-format stream-json` exits only when `stdin` is closed. Dropping
/// `stdin` when `pending_turns` reaches `0` (while holding `WRITER`) ensures
/// late `POST /enqueue` calls either write before EOF or receive `Closed` (`409`).
pub struct OpenWriter {
    pub stdin: ChildStdin,
    pub pending_turns: usize,
}

pub static WRITER: Mutex<Option<OpenWriter>> = Mutex::const_new(None);
