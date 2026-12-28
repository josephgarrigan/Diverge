//! Removing a log.

use super::{Book, Error};
use crate::store::Store;

/// Remove `book`'s log, whole; one never appended to is nothing to
/// remove.
pub async fn remove<B: Book>(store: &Store, book: B) -> Result<(), Error> {
    let mut conn = store.logs().await?;
    sqlx::query("DELETE FROM diverge.logs WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type")
        .bind(book.owner())
        .bind(B::OWNER_TYPE)
        .execute(&mut *conn)
        .await?;
    Ok(())
}
