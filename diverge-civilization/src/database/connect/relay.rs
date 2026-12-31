//! Everything after the handshake, relayed unread.

use std::time::Instant;

use bytes::{Bytes, BytesMut};
use postgres_protocol::message::frontend;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::sync::watch;

use super::{Server, oversized, refused};

/// How much of the database's writing is read at once: at most one
/// frame, [`CHUNK_SIZE`](diverge_sdk::CHUNK_SIZE). A read takes what
/// has arrived, so a frame is only as large as a bulk transfer makes
/// it.
const READ_CHUNK: usize = diverge_sdk::CHUNK_SIZE;

/// Relay until either end ends: what the container writes to the
/// database as it comes, the civilization keeping count of message
/// boundaries by the five-byte headers and reading nothing else, so
/// that the container's socket ending is a `Terminate` when the
/// stream was at a boundary and the socket closed otherwise; what the
/// database says to the container as it comes, its end the container
/// socket closed. The container reading no more ends that way at once.
/// Every piece either way is a use of the container. A
/// piece the container writes that is [`oversized`] goes nowhere: it is
/// told so, and both sockets are closed.
pub async fn relay(server: Server, mut from_container: tokio::sync::mpsc::Receiver<Bytes>, to_container: tokio::sync::mpsc::Sender<Bytes>, touched: watch::Sender<Instant>) {
    let (mut reading, mut writing) = tokio::io::split(server);
    let touching = touched.clone();
    let refusing = to_container.clone();
    // Whether what was written was refused.
    let outbound = async move {
        let mut remaining = 0usize;
        let mut header = Vec::with_capacity(5);
        while let Some(bytes) = from_container.recv().await {
            touching.send_replace(Instant::now());
            if oversized(&bytes) {
                let _ = refusing.send(refused()).await;
                return true;
            }
            if writing.write_all(&bytes).await.is_err() {
                return false;
            }
            boundaries(&bytes, &mut remaining, &mut header);
        }
        if remaining == 0 && header.is_empty() {
            let mut terminate = BytesMut::new();
            frontend::terminate(&mut terminate);
            let _ = writing.write_all(&terminate).await;
        }
        let _ = writing.shutdown().await;
        false
    };
    let inbound = async move {
        let mut buffer = vec![0u8; READ_CHUNK];
        loop {
            let read = tokio::select! {
                read = reading.read(&mut buffer) => read,
                // Nobody is left to read it, however long the database
                // would yet take to say it.
                () = to_container.closed() => return,
            };
            match read {
                Ok(0) | Err(_) => return,
                Ok(read) => {
                    touched.send_replace(Instant::now());
                    if to_container.send(Bytes::copy_from_slice(&buffer[..read])).await.is_err() {
                        return;
                    }
                }
            }
        }
    };
    tokio::pin!(outbound, inbound);
    tokio::select! {
        refused = &mut outbound => if !refused {
            inbound.await;
        },
        () = &mut inbound => {
            outbound.await;
        }
    }
}

/// Walk `bytes` through the container's message boundaries:
/// `remaining` is how much of the current message is still to come,
/// `header` the bytes of the next header seen so far when a header
/// was split across pieces.
fn boundaries(bytes: &[u8], remaining: &mut usize, header: &mut Vec<u8>) {
    let mut rest = bytes;
    while !rest.is_empty() {
        if *remaining > 0 {
            let taken = (*remaining).min(rest.len());
            *remaining -= taken;
            rest = &rest[taken..];
            continue;
        }
        let needed = 5 - header.len();
        let taken = needed.min(rest.len());
        header.extend_from_slice(&rest[..taken]);
        rest = &rest[taken..];
        if header.len() == 5 {
            let length = u32::from_be_bytes([header[1], header[2], header[3], header[4]]);
            *remaining = usize::try_from(length).unwrap_or(0).saturating_sub(4);
            header.clear();
        }
    }
}
