//! A civilization connection carried as a pair of channels, served
//! in-process.

use std::pin::Pin;
use std::sync::Arc;
use std::time::Instant;

use bytes::Bytes;
use diverge_sdk::shared::containers::civilization as pair;
use diverge_sdk::wire::connection::Connection;
use diverge_sdk::wire::encode::{Encode as _, Writer};
use diverge_sdk::wire::frame::server::ServerFrame;
use futures_util::{Stream, stream};
use tokio::sync::mpsc::{self};

use super::{Held, client};
use crate::civilization::Civilization;
use crate::judge::Who;

/// The civilization's half of a connection carried as a pair: its server frames, one
/// per item, for as long as the session lives.
pub type PairFrames = Pin<Box<dyn Stream<Item = pair::server::Owned> + Send>>;

/// Serve the far side's client frames, arriving on `from`, as a
/// connection carried inside the process for `who` — a container's
/// program — by the same session and dispatch a socket gets, no token
/// passing; what
/// comes back is the session's frames as the civilization's half of the
/// pair. Where `held` is given — a container's, by its run's
/// answerer — every frame received is noted as a use of the
/// container, and every scope the program opens holds the container
/// up for the scope's life: see [`Held`]. The far side's
/// channel closing ends the session, and the session ending ends the
/// stream.
pub fn serve_pair(civilization: Arc<Civilization>, who: Who, mut from: mpsc::Receiver<pair::client::Owned>, held: Option<Held>) -> PairFrames {
    let (to_session, incoming) = mpsc::unbounded_channel::<Bytes>();
    let (outgoing, from_session) = mpsc::unbounded_channel::<Bytes>();
    let touched = held.as_ref().map(|held| held.touched.clone());
    tokio::spawn(async move {
        while let Some(owned) = from.recv().await {
            let mut bytes = Vec::new();
            if owned.as_frame().encode(&mut Writer::new(&mut bytes)).is_err() {
                continue;
            }
            if let Some(touched) = &touched {
                touched.send_replace(Instant::now());
            }
            if to_session.send(Bytes::from(bytes)).is_err() {
                break;
            }
        }
    });
    tokio::spawn(async move {
        client(Connection::Local { incoming, outgoing }, who, civilization, held).await;
    });
    Box::pin(stream::unfold(from_session, |mut from_session| async move {
        loop {
            let bytes = from_session.recv().await?;
            let Ok(frame) = ServerFrame::decode(&bytes) else {
                continue;
            };
            let Ok(frame) = pair::server::Frame::try_from(frame) else {
                continue;
            };
            return Some((pair::server::Owned::from(frame), from_session));
        }
    }))
}
