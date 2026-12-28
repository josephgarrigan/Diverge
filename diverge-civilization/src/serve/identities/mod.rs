//! The civilization's identities: listed, each with its tags and where it is
//! kept; one of them got, likewise; their tags put on and taken off; one
//! signed in, and one deleted.

use std::collections::BTreeMap;

use diverge_sdk::civilization::endpoints::identities::list::server::response::{Identity, Source};
use diverge_sdk::identities::Name;
use diverge_sdk::shared;
use sqlx::PgConnection;

use crate::civilization::Civilization;
use crate::store;

pub mod delete;
pub mod get;
pub mod list;
pub mod login;
pub mod tag;
pub mod untag;

/// Every identity the civilization has, as a list answers it, by issuer and
/// then subject, with the tags the civilization keeps on it: those of its
/// database; where it uses the root's files, those of them the database does
/// not have; and, as missing, those in neither that have tags, or that a
/// record of a remote civilization names as our account there. The files that could not be read are the inner error.
pub(crate) async fn held(conn: &mut PgConnection, civilization: &Civilization) -> Result<Result<Vec<Identity>, String>, store::Error> {
    let mut tagged = store::identities::all(conn).await?;
    // The missing first, so that whoever has one has it over them.
    let mut kept: BTreeMap<Name, Source> = tagged
        .keys()
        .cloned()
        .chain(store::in_use::identities(conn).await?)
        .map(|identity| (Name { issuer: identity.issuer, subject: identity.subject }, Source::Missing))
        .collect();
    if let Some(files) = civilization.authenticator.files() {
        match files.list().await {
            Ok(names) => kept.extend(names.into_iter().map(|name| (name, Source::Filesystem))),
            Err(error) => return Ok(Err(error.to_string())),
        }
    }
    // Over the files': an identity in both is the database's.
    kept.extend(store::identities::names(conn).await?.into_iter().map(|name| (name, Source::Postgres)));
    Ok(Ok(kept
        .into_iter()
        .map(|(name, source)| {
            let key = shared::Identity { issuer: name.issuer, subject: name.subject };
            let tags = tagged.remove(&key).unwrap_or_default();
            Identity { issuer: key.issuer, subject: key.subject, tags, source }
        })
        .collect()))
}
