//! What a container's program declared it may ask of the civilization, kept
//! on its row once its run is up.

use diverge_sdk::shared::permission::Grant;

use crate::civilization::{Civilization, Kind};
use crate::judge::Container;
use crate::store::{self, agents, tools};

/// Keep `permissions` — what the run's registration declared, empty
/// for a program that declared none — on the container's row, as what
/// it last declared, and tell its lists. Written at every start, so
/// the row follows the image.
pub async fn record(civilization: &Civilization, container: Container, permissions: &[Grant]) -> Result<(), store::Error> {
    let mut conn = civilization.store.acquire().await?;
    match container {
        Container::Agent(id) => {
            agents::set_permissions(&mut conn, id, permissions).await?;
            civilization.live.changed(Kind::Agents);
        }
        Container::Tool(id) => {
            tools::set_permissions(&mut conn, id, permissions).await?;
            civilization.live.changed(Kind::Tools);
        }
    }
    Ok(())
}
