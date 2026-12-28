//! Making a compartment before any connection has.

use diverge_sdk::civilization::endpoints::postgres::compartments::create::client::request;
use diverge_sdk::civilization::endpoints::postgres::compartments::create::server::response::Frame;
use diverge_sdk::civilization::grant::postgres_compartments::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{Admitted, Refused, admit};
use crate::civilization::Civilization;
use crate::database::{self, Making, Refusal};
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store;

/// Answer the create and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// The rules, in order:
///
/// 1. `Forbidden` with no `create` grant at all.
/// 2. A compartment on record already is `Exists`, or `Forbidden`
///    where the grants do not reach it; `NotFound` where what it would
///    be of is not there; `Forbidden` where the grants do not reach
///    what it would be: [`admit`].
/// 3. Else made, as a first connection makes one — its record, its
///    role and its database, by [`provisioned`](database::provisioned),
///    which looks again, under its lock, that what it is of is there.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let (compartment, kind) = {
        let mut conn = civilization.store.acquire().await?;
        // Rule 1.
        let Some(standing) = Standing::of(&mut conn, who).await? else {
            return Ok(Frame::Forbidden);
        };
        if !judge::postgres_compartments::holds(&standing, Over::Create) {
            return Ok(Frame::Forbidden);
        }
        // Rule 2.
        match admit(&mut conn, &standing, Over::Create, &frame.compartment).await? {
            Ok(Admitted::Recorded(_)) => return Ok(Frame::Exists),
            Ok(Admitted::Unmade(compartment, kind)) => (compartment, kind),
            Err(Refused::NotFound) => return Ok(Frame::NotFound),
            Err(Refused::Forbidden) => return Ok(Frame::Forbidden),
        }
    };
    // Rule 3.
    Ok(match database::provisioned(civilization, &compartment, kind, Making { tool: None, of: true }, 0).await {
        Ok(_) => Frame::Created,
        Err(Refusal::Absent(_)) => Frame::NotFound,
        Err(Refusal::Failed(why)) => Frame::Error(reply::failure(&why)),
    })
}
