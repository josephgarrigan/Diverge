//! What containers hold: the templates they were made from; and what
//! the records of remote civilizations do: the identities they are
//! reached as.
//!
//! A template is in use while a container made from it exists, and a tool
//! template while an agent template lists it as well. It is
//! a fact of the records, not of what runs, so it survives a restart
//! as the records do.

use std::collections::HashSet;

use diverge_sdk::shared::Identity;
use sqlx::{PgConnection, Row as _};

use crate::store::Error;

/// The ids of every agent template some agent was made from.
pub async fn agents_templates(conn: &mut PgConnection) -> Result<HashSet<String>, Error> {
    ids(conn, "SELECT DISTINCT template AS id FROM diverge.agents").await
}

/// The ids of every tool template some tool is made from, or some agent
/// template lists.
pub async fn tools_templates(conn: &mut PgConnection) -> Result<HashSet<String>, Error> {
    ids(conn, "SELECT template AS id FROM diverge.tools UNION SELECT tools_template FROM diverge.agents_templates_tools").await
}

/// Whether a record of a remote civilization names the identity as our
/// account there. What refuses the identity's delete.
pub async fn identity(conn: &mut PgConnection, identity: &Identity) -> Result<bool, Error> {
    let row = sqlx::query("SELECT EXISTS (SELECT 1 FROM diverge.civilizations WHERE identity_issuer = $1 AND identity_subject = $2) AS held")
        .bind(&identity.issuer)
        .bind(&identity.subject)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.try_get("held")?)
}

/// Every identity some record of a remote civilization names as our account
/// there.
pub async fn identities(conn: &mut PgConnection) -> Result<Vec<Identity>, Error> {
    let rows = sqlx::query("SELECT DISTINCT identity_issuer, identity_subject FROM diverge.civilizations").fetch_all(&mut *conn).await?;
    rows.iter()
        .map(|row| Ok(Identity { issuer: row.try_get("identity_issuer")?, subject: row.try_get("identity_subject")? }))
        .collect()
}

/// The `id` column of every row of `query`.
async fn ids(conn: &mut PgConnection, query: &'static str) -> Result<HashSet<String>, Error> {
    let rows = sqlx::query(query).fetch_all(&mut *conn).await?;
    let mut ids = HashSet::with_capacity(rows.len());
    for row in &rows {
        let id: Option<String> = row.try_get("id")?;
        ids.insert(id.unwrap_or_default());
    }
    Ok(ids)
}
