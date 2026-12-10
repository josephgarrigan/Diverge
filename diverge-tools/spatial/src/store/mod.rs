//! Where everyone stands, in the tool's database.
//!
//! One table: a row per agent that has ever stood somewhere, keyed by
//! the agent's template and index. The row is a cache of a fact the
//! daemon also holds — the agent's position tag — written after the
//! tag is on and cleared after it is off, so the database never says
//! an agent is somewhere the daemon does not.

pub mod positions;
mod schema;

use diverge_sdk::container_proxy::inside::{Client, Scope};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::sync::OnceCell;

use crate::failure::Failure;

/// The pool, made and the tables ensured on the first call that needs
/// the database. A failure leaves nothing behind, so the next call
/// tries again.
#[derive(Default)]
pub struct Store {
    pool: OnceCell<PgPool>,
}

impl Store {
    /// The pool, through the proxy's loopback pgwire.
    ///
    /// The database is the `template` one: every container made from
    /// this template stands in one world, which is what a plane with a
    /// `template` scope means. `SPATIAL_TEST_DATABASE_URL` is a test
    /// seam only — the tests run the program outside a container,
    /// where there is no proxy to dial — and a deployed image never
    /// sets it.
    pub async fn pool(&self, client: &Client) -> Result<&PgPool, Failure> {
        self.pool
            .get_or_try_init(|| async {
                let url = std::env::var("SPATIAL_TEST_DATABASE_URL").unwrap_or_else(|_| client.postgres_url(Scope::Template));
                let pool = PgPoolOptions::new().max_connections(4).connect(&url).await?;
                schema::ensure(&pool).await?;
                Ok::<_, Failure>(pool)
            })
            .await
    }
}
