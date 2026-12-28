//! A cancel request, sent on for its holder's own session.

use bytes::BytesMut;
use postgres_protocol::message::frontend;
use tokio::io::AsyncWriteExt as _;

use super::dial;
use crate::civilization::Civilization;
use crate::database::Holder;

/// Send the cancel on to the database, on a fresh connection as
/// Postgres expects, when the backend key is one a session of this
/// holder was given; any other is dropped unanswered. A container, and
/// a client, cancels only its own queries.
pub async fn cancel(civilization: &Civilization, holder: &Holder, process_id: i32, secret_key: i32) {
    if civilization.live.backend_owner((process_id, secret_key)).await.as_ref() != Some(holder) {
        return;
    }
    let Ok((mut server, _)) = dial::dial(&civilization.database).await else {
        return;
    };
    let mut request = BytesMut::new();
    frontend::cancel_request(process_id, secret_key, &mut request);
    let _ = server.write_all(&request).await;
    let _ = server.shutdown().await;
}
