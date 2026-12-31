//! Which accounts are administrators.

use diverge_sdk::shared::Identity;
use sqlx::PgConnection;

use crate::store::Error;

/// Make the administrators exactly the identities of `admins`, the
/// configuration's, which is read once: this runs at the start, before
/// anything reads an account. The rules:
///
/// 1. **One no longer named is an administrator no more**, and otherwise
///    as it was: an account, with the authorizer, the tags and the log
///    it has. One this made has `None`, and so may do nothing from
///    then on, unless its authorizer was edited.
/// 2. **One named is an administrator.** The account its identity is,
///    where there is one, its authorizer kept and asked nothing while it
///    is one; else an account made here, its authorizer `None`, with no
///    creator.
///
/// Both are the caller's one transaction.
pub async fn sync_admins(conn: &mut PgConnection, admins: &[Identity]) -> Result<(), Error> {
    let issuers: Vec<&str> = admins.iter().map(|identity| identity.issuer.as_str()).collect();
    let subjects: Vec<&str> = admins.iter().map(|identity| identity.subject.as_str()).collect();
    // Rule 1.
    sqlx::query(
        "UPDATE diverge.accounts AS account SET admin = false
          WHERE account.admin AND NOT EXISTS (
              SELECT 1 FROM unnest($1::TEXT[], $2::TEXT[]) AS named (issuer, subject)
               WHERE named.issuer = account.issuer AND named.subject = account.subject
          )",
    )
    .bind(&issuers)
    .bind(&subjects)
    .execute(&mut *conn)
    .await?;
    // Rule 2.
    sqlx::query(
        "INSERT INTO diverge.accounts AS account (issuer, subject, authorizer, admin)
         SELECT DISTINCT named.issuer, named.subject, '\"none\"'::jsonb, true FROM unnest($1::TEXT[], $2::TEXT[]) AS named (issuer, subject)
         ON CONFLICT (issuer, subject) DO UPDATE SET admin = true WHERE NOT account.admin",
    )
    .bind(&issuers)
    .bind(&subjects)
    .execute(&mut *conn)
    .await?;
    Ok(())
}
