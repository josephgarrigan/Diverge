//! Listing agents, and keeping the list.

use std::future::Future;

use diverge_sdk::daemon::endpoints::agents::list::client::request::{self, Filter};
use diverge_sdk::daemon::endpoints::agents::list::server::response::{Agent, Frame};
use diverge_sdk::daemon::grant::agents::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::Failure;
use crate::daemon::{Daemon, Kind};
use crate::judge::{self, Standing, Who, filter};
use crate::logs;
use crate::serve::stream::{self, Source};
use crate::serve::reply;
use crate::store::{AgentId, agents};

/// Send the list and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, daemon: &Daemon) {
    if let Err(error) = serve(&scope, frame, who, daemon).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// One `Forbidden` with no `list` grant at all; else every agent any
/// `list` grant reaches that the request's filter lets through, oldest
/// created first, the first `count` of them, one frame each, then the
/// word that the list is whole — and from then on each agent added,
/// changed or removed as the records, the attachments and the runs
/// change, until the client cancels. The log's length is as of the
/// agent's last change of state, not of its last line: the log's own
/// growth is read on `agents logs`.
async fn serve(scope: &ScopeHandle, frame: request::Frame, who: Who, daemon: &Daemon) -> Result<(), Failure> {
    let standing = {
        let mut conn = daemon.store.acquire().await?;
        Standing::of(&mut conn, who).await?
    };
    let Some(standing) = standing else {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    };
    if !judge::agents::holds(&standing, Over::List) {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    }
    let source = Listed {
        daemon,
        standing: &standing,
        filter: &frame.filter,
    };
    stream::listing(scope, daemon, &[Kind::Agents, Kind::Tools, Kind::Tools], frame.count, &source, Frame::from)
    .await
}

/// The agents as the caller may list them now.
struct Listed<'a> {
    daemon: &'a Daemon,
    standing: &'a Standing,
    filter: &'a Filter,
}

impl Source for Listed<'_> {
    type Key = AgentId;
    type Item = Agent;
    type Error = Failure;

    fn read(&self) -> impl Future<Output = Result<Vec<(AgentId, Agent)>, Failure>> + Send {
        async move {
            let all = {
                let mut conn = self.daemon.store.acquire().await?;
                agents::all(&mut conn).await?
            };
            let states = self.daemon.live.agent_states().await;
            let mut listed = Vec::new();
            for agent in &all {
                let state = states.get(&agent.id).copied().unwrap_or_default();
                if !judge::agents::over(self.standing, Over::List, agent, state) || !filter::agents::test(self.filter, agent, state) {
                    continue;
                }
                let logs_index = logs::count(&self.daemon.logs, agent.id).await?;
                listed.push((agent.id, agent.report(state.active, state.deployed, logs_index)));
            }
            Ok(listed)
        }
    }
}
