//! The corpus, in the tool's own compartment.
//!
//! The tables: [`schema`] makes them; [`entries`] admits an entry, reads
//! it back, appends a determination and reads one; [`stories`] is the
//! story ledger on top of both — a state is a receipt, and the machine
//! is a table. A revision links to the one before it by hash, and so
//! does a receipt, so the bytes on disk either recompute to the head or
//! they do not.

pub mod entries;
mod schema;
pub mod stories;

use std::collections::BTreeMap;

use diverge_sdk::container_proxy::inside::Client;
use serde_json::Value;
use sha2::{Digest as _, Sha256};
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
    /// The pool, through the proxy's loopback pgwire, on the
    /// `template` compartment: one corpus serves every agent that
    /// declares the tool. The domain is the corpus's, and the tables are
    /// ensured under it — a corpus made before determinations carried a
    /// domain has its rows adopted by the domain now configured.
    ///
    /// # The one override, and that a deployed image cannot have it
    ///
    /// `CORPUS_TEST_DATABASE_URL` lets the program run outside a
    /// container, where there is no proxy to hand out a URL. It is read
    /// only when the crate is built with the non-default
    /// `test-database-url` feature, which the Containerfile and any
    /// release build do not enable — so in a deployed image the variable
    /// does not exist, and the compartment the daemon injected is the
    /// only database there is.
    pub async fn pool(&self, client: &Client, domain: &str) -> Result<&PgPool, Failure> {
        self.pool
            .get_or_try_init(|| async {
                let url = match test_database_url() {
                    Some(url) => url,
                    None => client.postgres_url(diverge_sdk::container_proxy::inside::Database::Template),
                };
                let pool = PgPoolOptions::new().max_connections(4).connect(&url).await?;
                schema::ensure(&pool, domain).await?;
                Ok::<_, Failure>(pool)
            })
            .await
    }
}

/// Whether a test build may name a database the proxy did not hand out.
///
/// The `test-database-url` feature is not enabled by the Containerfile
/// or any release build, so in an image this is `None` and
/// `CORPUS_TEST_DATABASE_URL` is a variable that does not exist.
#[cfg(feature = "test-database-url")]
fn test_database_url() -> Option<String> {
    std::env::var("CORPUS_TEST_DATABASE_URL").ok()
}

/// A build without the feature has no override at all, whatever the
/// environment says.
#[cfg(not(feature = "test-database-url"))]
fn test_database_url() -> Option<String> {
    None
}

/// A value as bytes that do not depend on the order a map happened to
/// hold: object keys sorted, no whitespace, arrays in order. Two
/// callers that send the same frontmatter get the same hash, which is
/// what makes "admitted twice changes nothing" true.
pub fn canonical(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let ordered: BTreeMap<&String, &Value> = map.iter().collect();
            let mut out = String::from("{");
            for (index, (key, value)) in ordered.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key).expect("a string is JSON"));
                out.push(':');
                out.push_str(&canonical(value));
            }
            out.push('}');
            out
        }
        Value::Array(items) => {
            let mut out = String::from("[");
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&canonical(item));
            }
            out.push(']');
            out
        }
        other => serde_json::to_string(other).expect("a scalar is JSON"),
    }
}

/// A revision's hash: the one before it, then the bytes it holds.
pub fn chain(previous: &[u8], payload: &str) -> Vec<u8> {
    let mut digest = Sha256::new();
    digest.update(previous);
    digest.update(payload.as_bytes());
    digest.finalize().to_vec()
}

/// Bytes as lower-case hex, which is how a hash is written to a caller.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The same object, written with its keys in another order, is the
    /// same bytes: a caller cannot change a hash by reordering a map.
    #[test]
    fn canonical_ignores_the_order_of_keys() {
        let one = canonical(&json!({ "b": 1, "a": { "y": 2, "x": 3 } }));
        let two = canonical(&json!({ "a": { "x": 3, "y": 2 }, "b": 1 }));
        assert_eq!(one, two);
        assert_eq!(one, r#"{"a":{"x":3,"y":2},"b":1}"#);
    }

    /// A chain is a chain: the same previous hash and bytes are the
    /// same hash, and any other previous hash is not.
    #[test]
    fn a_chain_depends_on_what_came_before() {
        let first = chain(b"", "one");
        let again = chain(b"", "one");
        let after = chain(&first, "two");
        assert_eq!(first, again);
        assert_ne!(after, first);
        assert_eq!(hex(&first).len(), 64);
    }

    /// A build without the feature cannot be talked into another
    /// database, whatever the environment says: this is the difference
    /// between a test's escape hatch and a deployed bypass.
    #[cfg(not(feature = "test-database-url"))]
    #[test]
    fn a_build_without_the_feature_has_no_override() {
        // SAFETY: this is the only test that touches the environment,
        // and it reads the value back on the same thread before any
        // other test is started.
        unsafe { std::env::set_var("CORPUS_TEST_DATABASE_URL", "postgresql://nobody@nowhere/nothing") };
        let url = test_database_url();
        unsafe { std::env::remove_var("CORPUS_TEST_DATABASE_URL") };
        assert!(url.is_none(), "a build without the feature must have no override at all");
    }
}
