//! A tool container's activity, off the run to its end.

use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use diverge_sdk::provider::endpoints::containers::client::WaitError;
use diverge_sdk::provider::endpoints::containers::tools::run::client::execute::{Event, ExecuteStream};
use futures_util::{FutureExt as _, StreamExt as _};

use super::lifecycle::End;
use super::{Ended, ToolRun, stop, tool_log};
use crate::civilization::Civilization;

/// Read the run's stream to its end: the proxy's `Active`, which
/// brackets the exchanges in flight there, is a use of the tool and
/// no hold — the civilization's own counts are what hold the run up, as
/// [`idle_tool`](super::idle_tool) states;
/// its `Inactive` is a use as well; and the stream's end or error the run over —
/// [`ended_tool`](stop::ended_tool), in a task of its own, which
/// releases what it holds — told as the end it was unless whoever
/// ended the run said first, as an agent's pump tells it: the
/// connection gone the provider lost, kept as no error; a finish the
/// run exited; any other failure kept as an `Error` item and the run
/// failed.
///
/// The pump is the one owner of the run's stream, as an agent's is,
/// under the same rules (see [`pump`](super::pump::pump)): the stream's
/// end is the run's; the pump is aborted only by the run's own end; a
/// panic is the run failing, an `Error` item kept and the run taken
/// down, never a run left live with its stream gone; and nothing else
/// lets the stream go.
pub async fn pump_tool(civilization: Arc<Civilization>, run: Arc<ToolRun>, stream: ExecuteStream) {
    let ended = match AssertUnwindSafe(read(&civilization, &run, stream)).catch_unwind().await {
        Ok(ended) => ended,
        Err(_) => {
            let words = "the civilization's reader of the run panicked".to_string();
            tool_log::note(&civilization, run.id, crate::logs::tool_error(tool_log::words(&words))).await;
            Ended::Failed(words)
        }
    };
    run.end_as(End::Unexpected(ended.reason())).await;
    stop::end_tool(civilization, run);
}

/// The stream read to its end, and how it ended.
async fn read(civilization: &Civilization, run: &ToolRun, mut stream: ExecuteStream) -> Ended {
    let mut ended = Ended::Finished;
    while let Some(event) = stream.next().await {
        match event {
            Ok(Event::Active | Event::Inactive) => run.touch(),
            Err(WaitError::Closed) => {
                ended = Ended::Closed;
                break;
            }
            Err(error) => {
                let words = error.to_string();
                tool_log::note(civilization, run.id, crate::logs::tool_error(tool_log::words(&words))).await;
                ended = Ended::Failed(words);
                break;
            }
        }
    }
    ended
}
