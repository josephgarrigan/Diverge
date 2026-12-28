//! One Postgres connection into a compartment, held for as long as
//! the scope is open.

use std::sync::Arc;
use std::time::Instant;

use bytes::Bytes;
use diverge_sdk::civilization::endpoints::postgres::compartments::connect::client::{channel_request, request};
use diverge_sdk::civilization::endpoints::postgres::compartments::connect::server::response::Frame;
use diverge_sdk::civilization::grant::postgres_compartments::Over;
use diverge_sdk::wire::decode::Decode as _;
use diverge_sdk::wire::frame::client::ClientFrame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use tokio::sync::{mpsc, watch};

use super::{Admitted, Refused, admit};
use crate::civilization::Civilization;
use crate::database::connect::{self, Asker, Client};
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store;

/// Serve the connection, or answer why there is none, and finish the
/// scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    match admitted(frame, who, civilization).await {
        Ok(Ok(client)) => serve(&scope, client, civilization).await,
        Ok(Err(answer)) => reply::reply(&scope, &answer).await,
        Err(error) => reply::reply(&scope, &Frame::Error(reply::failure(&error))).await,
    }
    scope.send_response_finish().await;
}

/// Who connects, to what, or the answer that says there is no
/// connection. The rules, in order:
///
/// 1. `Forbidden` with no `connect` grant at all.
/// 2. A compartment on record is reached as it is, whatever it was
///    of; `Forbidden` where the grants do not reach it.
/// 3. One not on record is made by this connection: `NotFound` where
///    what it would be of is not there, `Forbidden` where the grants
///    do not reach what it would be.
async fn admitted(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Result<Client, Frame>, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    // Rule 1.
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Err(Frame::Forbidden));
    };
    if !judge::postgres_compartments::holds(&standing, Over::Connect) {
        return Ok(Err(Frame::Forbidden));
    }
    let holder = standing.creator.clone();
    Ok(match admit(&mut conn, &standing, Over::Connect, &frame.compartment).await? {
        // Rule 2.
        Ok(Admitted::Recorded(entry)) => Ok(Client {
            holder,
            compartment: entry.compartment,
            kind: entry.kind,
            made: true,
        }),
        // Rule 3.
        Ok(Admitted::Unmade(compartment, kind)) => Ok(Client {
            holder,
            compartment,
            kind,
            made: false,
        }),
        Err(Refused::NotFound) => Err(Frame::NotFound),
        Err(Refused::Forbidden) => Err(Frame::Forbidden),
    })
}

/// The connection, from the client's first byte to its end: the scope
/// bridged to the two ways of [`connect::run`], which is what serves a
/// container's connection too.
///
/// The rules:
///
/// 1. **Three things run beside each other, and none waits on
///    another**: the connection itself; what the database says, sent
///    on as `Bytes` as the client takes it; and what the client says,
///    handed in as the connection takes it. A send the client is slow
///    to take never holds up what it writes, nor the other way.
/// 2. **Each `Bytes` channel is finished once its bytes are taken**
///    toward the database, which is what paces the client: one piece
///    in flight.
/// 3. **The scope ends** when everything the database said has been
///    sent after the connection ended; at the client's `Close`; or at
///    the client gone. Ending drops the connection, which closes the
///    session at the database.
/// 4. **A channel that is neither** is finished and does nothing.
async fn serve(scope: &ScopeHandle, client: Client, civilization: &Arc<Civilization>) {
    // One piece deep each way: the database is read only as fast as
    // the client takes what it said, and the client is.
    let (to_database, from_client) = mpsc::channel::<Bytes>(1);
    let (to_client, mut from_database) = mpsc::channel::<Bytes>(1);
    // A client's connection holds no container up: nothing reads this.
    let (touched, _) = watch::channel(Instant::now());
    let run = connect::run(Arc::clone(civilization), Asker::Client(client), from_client, to_client, touched);
    // Rule 1: what the database says, out.
    let out = async {
        while let Some(bytes) = from_database.recv().await {
            reply::reply(scope, &Frame::Bytes(bytes)).await;
        }
    };
    // Rule 1: what the client says, in.
    let inward = async {
        // Rule 3: the client gone.
        while let Some(bytes) = scope.recv_channel_request().await {
            let Ok(ClientFrame::ChannelRequest { channel, payload, .. }) = ClientFrame::decode(&bytes) else {
                continue;
            };
            match channel_request::Frame::decode(payload) {
                // Rule 3.
                Ok(channel_request::Frame::Close) => return,
                // Rule 2. A connection that is over takes nothing,
                // and the channel is finished all the same.
                Ok(channel_request::Frame::Bytes(said)) => {
                    let _ = to_database.send(Bytes::copy_from_slice(said)).await;
                    scope.send_channel_response_finish(channel).await;
                }
                // Rule 4.
                Err(_) => scope.send_channel_response_finish(channel).await,
            }
        }
    };
    tokio::pin!(run, out, inward);
    let mut running = true;
    loop {
        tokio::select! {
            // The connection is over: what it said is still sent.
            () = &mut run, if running => running = false,
            // Rule 3.
            () = &mut out => return,
            () = &mut inward => return,
        }
    }
}
