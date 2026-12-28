use std::sync::Arc;

use futures_util::StreamExt as _;
use tokio::sync::mpsc;

use super::super::{Encoders, encoded};
use super::send::{Stop, finish, respond_bytes};
use crate::provider::client::Civilization;
use crate::wire::client::handle::Handle;
use crate::wire::decode::Decode as _;
use crate::wire::frame;
use crate::shared::containers::civilization;

pub(crate) async fn civilization<D: Civilization>(
    handle: &Handle,
    scope: u32,
    channel: u32,
    connection_id: u32,
    session: Arc<D>,
    encoders: Encoders,
) -> Result<(), Stop> {
    // The half this end opens is built first: a family that cannot
    // open one — a connector, whose container's asks go to its runner
    // — refuses the connection without a session having been made for
    // it.
    let Some(half) = (encoders.civilization_half)(connection_id) else {
        return finish(handle, scope, channel).await;
    };
    // One frame deep, as the postgres half is.
    let (from_program, receiver) = mpsc::channel(1);
    let Some(from_civilization) = session.connect(connection_id, receiver).await else {
        return finish(handle, scope, channel).await;
    };
    let mut from_civilization = std::pin::pin!(from_civilization);
    let Ok(mut own) = handle.send_channel_request(scope, &half).await else {
        return finish(handle, scope, channel).await;
    };
    let mut forward = tokio::spawn(async move {
        while let Some(bytes) = own.response_receiver.recv().await {
            match frame::server::ServerFrame::decode(&bytes) {
                Ok(frame::server::ServerFrame::ChannelResponse { payload, .. }) => {
                    let Ok(frame) = civilization::client::Frame::decode(payload) else {
                        break;
                    };
                    if from_program.send(civilization::client::Owned::from(frame)).await.is_err() {
                        break;
                    }
                }
                Ok(frame::server::ServerFrame::ChannelResponseFinish { .. }) => break,
                _ => break,
            }
        }
    });
    let mut joined = false;
    let sent = async {
        loop {
            let frame = tokio::select! {
                next = from_civilization.next() => next,
                // The provider's half ended — its finish, or the scope
                // with it: the conduit is over. A provider sends no
                // cancel; this is the outcome that stops this half.
                _ = &mut forward => {
                    joined = true;
                    break;
                }
            };
            let Some(frame) = frame else {
                break;
            };
            let Some(bytes) = encoded(&frame.as_frame()) else {
                break;
            };
            respond_bytes(handle, scope, channel, &bytes).await?;
        }
        finish(handle, scope, channel).await
    }
    .await;
    if !joined {
        let _ = forward.await;
    }
    sent
}
