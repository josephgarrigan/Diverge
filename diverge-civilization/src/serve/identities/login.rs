//! Signing an identity in at the civilization, kept in its database.

use diverge_sdk::civilization::endpoints::identities::login::client::request;
use diverge_sdk::civilization::endpoints::identities::login::server::response::{Frame, Pending};
use diverge_sdk::identities::{Error, Name};
use diverge_sdk::shared::Identity;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::serve::{files, reply};
use crate::store;

/// Serve the login and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// The rules:
///
/// 1. **Never waiting.** One login of an identity at a time: `Held` at
///    once while another is under way, and nothing asked of the issuer. A login that cannot begin otherwise —
///    the issuer unreached, its document lacking a device endpoint, its
///    refusal — is the one `Error`.
/// 2. **The code.** Begun, exactly one `Pending`: the user code and where
///    it is approved, never the device code.
/// 3. **The outcome.** The issuer polled until the code is decided or
///    expires: `SignedIn` once the identity is in the database —
///    replacing one already there, and used from then on in place of a
///    file of the same identity, which is left as it is — `Denied`, `Expired`, `OtherSubject` for an
///    approval as another identity, which writes nothing, or `Error`.
/// 4. **A cancel**, or the client's connection ending, ends the poll:
///    the login dropped, another free to begin, nothing written, and no
///    outcome sent.
/// 5. **Not presented.** Which identity the civilization is stays its
///    configuration's: a new identity is one it has, and only that.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Civilization) -> Result<(), store::Error> {
    let name = Name { issuer: frame.issuer, subject: frame.subject };
    // Rule 1.
    let identities = civilization.authenticator.identities();
    let pending = match identities.try_login(&name, &frame.client_id, frame.scope.as_deref().unwrap_or(""), frame.resource.as_deref()).await {
        Ok(pending) => pending,
        Err(Error::Held(_)) => {
            reply::reply(scope, &Frame::Held).await;
            return Ok(());
        }
        Err(error) => {
            reply::reply(scope, &Frame::Error(reply::failure(&error))).await;
            return Ok(());
        }
    };
    // Rule 2.
    reply::reply(
        scope,
        &Frame::Pending(Pending {
            user_code: pending.user_code.clone(),
            verification_uri: pending.verification_uri.clone(),
            verification_uri_complete: pending.verification_uri_complete.clone(),
            expires_in: pending.expires_in,
        }),
    )
    .await;
    // Rules 3 and 4.
    let outcome = tokio::select! {
        outcome = pending.wait() => outcome,
        () = files::cancelled(scope) => return Ok(()),
    };
    let answer = match outcome {
        Ok(name) => Frame::SignedIn(identity(name)),
        Err(Error::Denied) => Frame::Denied,
        Err(Error::Expired) => Frame::Expired,
        Err(Error::OtherSubject { answered, .. }) => Frame::OtherSubject(identity(answered)),
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(scope, &answer).await;
    Ok(())
}

/// An identity's name, as the wire carries one.
fn identity(name: Name) -> Identity {
    Identity { issuer: name.issuer, subject: name.subject }
}
