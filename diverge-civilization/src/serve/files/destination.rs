//! Where a transfer lands.

use diverge_sdk::civilization::transfer::Destination;
use sqlx::PgConnection;

use crate::civilization::Civilization;
use crate::serve;
use crate::store;

/// Whether the agent or the tool a transfer lands in is there.
pub async fn there(conn: &mut PgConnection, civilization: &Civilization, destination: &Destination) -> Result<bool, store::Error> {
    Ok(match destination {
        Destination::Agent { agent, .. } => store::agents::by_reference(conn, agent, false).await?.is_some(),
        Destination::Tool { tool, .. } => serve::tools::resolve(conn, civilization, tool, false).await?.is_some(),
    })
}
