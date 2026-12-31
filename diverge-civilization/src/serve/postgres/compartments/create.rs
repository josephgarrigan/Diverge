//! Making a compartment before any connection has.

use diverge_sdk::civilization::endpoints::postgres::compartments::create::client::request;
use diverge_sdk::civilization::endpoints::postgres::compartments::create::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{Admitted, admit};
use crate::civilization::Civilization;
use crate::database::{self, Refusal};
use crate::serve::reply;
use crate::store;

/// Answer the create and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// The rules, in order:
///
/// 1. A compartment on record already is `Exists`; `NotFound` where what
///    it would be of is not there: [`admit`].
/// 2. Else made, as a first connection makes one — its record, its
///    role and its database, by [`provisioned`](database::provisioned),
///    which looks again, under its lock, that what it is of is there.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let (compartment, kind) = {
        let mut conn = civilization.store.acquire().await?;
        // Rule 1.
        match admit(&mut conn, &frame.compartment).await? {
            Some(Admitted::Recorded(_)) => return Ok(Frame::Exists),
            Some(Admitted::Unmade(compartment, kind)) => (compartment, kind),
            None => return Ok(Frame::NotFound),
        }
    };
    // Rule 2.
    Ok(match database::provisioned(civilization, &compartment, kind, None, 0).await {
        Ok(_) => Frame::Created,
        Err(Refusal::Absent(_)) => Frame::NotFound,
        Err(Refusal::Failed(why)) => Frame::Error(reply::failure(&why)),
    })
}
