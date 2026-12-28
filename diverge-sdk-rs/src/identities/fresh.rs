//! A token, good for as long as asked.

use std::time::Duration;

use super::claims::now;
use super::refresh::refresh;
use super::{Credential, Error, Identities, Key, Name, Record, Token};

impl Identities {
    /// `name`'s access token, good for longer than `valid_for` from
    /// now, and bound to the identity's key on this host: the one
    /// presented — see the [rules](super), rule 4.
    pub async fn access_token(&self, name: &Name, valid_for: Duration) -> Result<Token, Error> {
        Ok(self.presentation(name, valid_for).await?.0)
    }

    /// `name`'s ID token, good for longer than `valid_for` from now,
    /// as [`access_token`](Self::access_token) is. An identity whose
    /// issuer answered no ID token at its last refresh, nor at its
    /// login, is [`Error::NoIdToken`]. It says who the identity is, to
    /// this host, and is presented to nobody.
    pub async fn id_token(&self, name: &Name, valid_for: Duration) -> Result<Token, Error> {
        Ok(self.fresh(name, valid_for, Record::id, false).await?.0)
    }

    /// What `name` presents in a handshake: its access token, good
    /// for longer than `valid_for` from now, and the key that token is
    /// bound to — read together, so that the one is the other's. The rules:
    ///
    /// 1. **The key first.** The identity's key is read, and made
    ///    where it has none — see [`Key`], rule 2.
    /// 2. **A token of another key is no token.** An access token held
    ///    that is bound to another key, or to none — one from before
    ///    the identity had a key — is refreshed, whatever its expiry.
    /// 3. **An issuer that binds no key cannot be presented.** A
    ///    refresh whose access token is still not bound to the key —
    ///    it is no JWT, or carries no `cnf.jkt`, or another's — is
    ///    [`Error::Unbound`]: the issuer does not bind its tokens as
    ///    RFC 9449 binds them, and no Diverge program takes a token
    ///    bound to no key.
    /// 4. **A new key signs in again.** Where the key was made now —
    ///    there was none, or one of a former kind, see [`Key`], rule 4
    ///    — a refresh the issuer refuses, or whose access token is not
    ///    bound to the new key, is [`Error::Rekeyed`]: the refresh
    ///    token is bound to the key that is gone.
    pub async fn presentation(&self, name: &Name, valid_for: Duration) -> Result<(Token, Key), Error> {
        self.fresh(name, valid_for, |record| Some(record.access()), true).await
    }

    /// The token `pick` takes from `name`'s record, and the identity's
    /// key, the token refreshed first when it is good for no longer
    /// than `valid_for` — or, where `bound` is set, when the access
    /// token held is not bound to the key. The rules:
    ///
    /// 1. **No turn for a good token**, where the storage
    ///    [reads whole](super::Storage::reads_whole): most asks end
    ///    there, and none waits for another.
    /// 2. **Looked at again under the turn.** Whoever had it before may
    ///    have refreshed the token.
    /// 3. **Never left halfway.** A refresh is a task of its own: once
    ///    the issuer has answered, the refresh token held is spent, and
    ///    the new one is kept whoever asked and has since gone.
    async fn fresh(&self, name: &Name, valid_for: Duration, pick: fn(&Record) -> Option<Token>, bound: bool) -> Result<(Token, Key), Error> {
        let until = now().saturating_add(i64::try_from(valid_for.as_secs()).unwrap_or(i64::MAX));
        // Rule 1.
        if self.storage.reads_whole() {
            let held = self.storage.read(name).await?.ok_or_else(|| Error::Missing(name.clone()))?;
            if let Some(good) = good(&held, until, pick, bound) {
                return Ok(good);
            }
        }
        // Rule 3.
        let renewed = tokio::spawn(renew(self.clone(), name.clone(), until, pick, bound)).await;
        match renewed {
            Ok(renewed) => renewed,
            Err(error) if error.is_panic() => std::panic::resume_unwind(error.into_panic()),
            Err(error) => Err(Error::Storage(Box::new(error))),
        }
    }
}

/// The token and the key `held` answers with as it is: the token good
/// past `until`, and bound to the key where `bound`. An identity with no
/// key has none to answer.
fn good(held: &Credential, until: i64, pick: fn(&Record) -> Option<Token>, bound: bool) -> Option<(Token, Key)> {
    let key = held.key.clone()?;
    if bound && !held.record.bound(&key.thumbprint()) {
        return None;
    }
    pick(&held.record).filter(|token| token.expires() > until).map(|token| (token, key))
}

/// Rules 2 and 3 of [`fresh`](Identities::fresh): `name`'s turn taken,
/// its token refreshed if it needs it still, and what was answered kept
/// before the turn is let go.
async fn renew(identities: Identities, name: Name, until: i64, pick: fn(&Record) -> Option<Token>, bound: bool) -> Result<(Token, Key), Error> {
    let storage = &identities.storage;
    let missing = || Error::Missing(name.clone());
    let turn = storage.turn(&name).await?.ok_or_else(missing)?;
    let held = storage.read(&name).await?.ok_or_else(missing)?;
    if let Some(good) = good(&held, until, pick, bound) {
        return Ok(good);
    }
    let Credential { mut record, key } = held;
    let (key, made) = match key {
        Some(key) => (key, false),
        None => (Key::generate(), true),
    };
    match refresh(&identities.http, &mut record, &key).await {
        Ok(()) => {}
        // Rule 4 of `presentation`: the refresh token is bound to the
        // key that is gone.
        Err(Error::SignedOut(_) | Error::Refused { .. }) if made => return Err(Error::Rekeyed(name)),
        Err(error) => return Err(error),
    }
    storage.refreshed(&record, &key).await?;
    drop(turn);
    let token = pick(&record).ok_or(Error::NoIdToken)?;
    if bound && !record.bound(&key.thumbprint()) {
        return Err(if made { Error::Rekeyed(name) } else { Error::Unbound(name) });
    }
    if token.expires() <= until {
        return Err(Error::TooShort { expires_in: token.expires().saturating_sub(now()) });
    }
    Ok((token, key))
}
