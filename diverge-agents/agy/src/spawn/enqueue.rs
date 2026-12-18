//! Enqueueing additional user messages into an active `agy` streaming session.

use diverge_sdk::container_proxy::inside::agent::run::request::Message;

use super::{echoes, stdin, writer};

/// No streaming `agy` run is open to accept new turns.
pub struct Closed;

pub async fn enqueue(messages: Vec<Message>, blocks: Vec<stdin::TextBlock>) -> Result<(), Closed> {
    let line = stdin::user_message_line(&blocks);
    let mut guard = writer::WRITER.lock().await;
    let Some(open) = guard.as_mut() else {
        return Err(Closed);
    };
    echoes::ECHOES.lock().await.push_back(Some(messages));
    match stdin::write_lines(&mut open.stdin, &line).await {
        Ok(()) => {
            open.pending_turns += 1;
            Ok(())
        }
        Err(_) => {
            *guard = None;
            let _ = echoes::ECHOES.lock().await.pop_back();
            Err(Closed)
        }
    }
}
