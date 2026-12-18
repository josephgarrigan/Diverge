//! Remembers the Antigravity conversation ID for continuation harvesting and `--conversation`.

use tokio::sync::Mutex;

static CONVERSATION_ID: Mutex<Option<String>> = Mutex::const_new(None);

pub async fn session_id() -> Option<String> {
    CONVERSATION_ID.lock().await.clone()
}

pub async fn remember(id: String) {
    if id.is_empty() {
        return;
    }
    let mut guard = CONVERSATION_ID.lock().await;
    if guard.is_none() {
        *guard = Some(id);
    }
}
