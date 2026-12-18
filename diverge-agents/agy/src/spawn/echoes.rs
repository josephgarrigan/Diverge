//! FIFO correlation queue between written stdin user turns and `user_input` step updates.

use std::collections::VecDeque;

use diverge_sdk::container_proxy::inside::agent::run::request::Message;
use tokio::sync::Mutex;

/// Each entry corresponds 1:1 with a `user` event written to `agy`'s stdin:
/// `None` for the initial `/run` prompt (already yielded at stream start),
/// `Some(messages)` for an enqueued batch (`POST /enqueue`).
pub static ECHOES: Mutex<VecDeque<Option<Vec<Message>>>> = Mutex::const_new(VecDeque::new());
