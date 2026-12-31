//! Removing a log.

use sqlx::Connection as _;

use super::{Book, Error, lock};
use crate::store::Store;

/// Remove `book`'s log, whole; one never appended to is nothing to
/// remove. A delete of its oldest that is under way ends first.
pub async fn remove<B: Book>(store: &Store, book: B) -> Result<(), Error> {
    let mut conn = store.logs().await?;
    let mut tx = conn.begin().await?;
    lock(&mut tx, &[book]).await?;
    sqlx::query("DELETE FROM diverge.logs WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type")
        .bind(book.owner())
        .bind(B::OWNER_TYPE)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
