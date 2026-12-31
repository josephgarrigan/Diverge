//! Listing agents, and keeping the list.

use std::future::Future;

use diverge_sdk::civilization::endpoints::agents::list::client::request::{self, Filter};
use diverge_sdk::civilization::endpoints::agents::list::server::response::{Agent, Frame};
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::Failure;
use crate::civilization::{Civilization, Kind};
use crate::judge::filter;
use crate::logs;
use crate::serve::stream::{self, Source};
use crate::serve::reply;
use crate::store::{AgentId, agents};

/// Send the list and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// Every agent the request's filter lets through, oldest created first,
/// the first `count` of them, one frame each, then the word that the list
/// is whole — and from then on each agent added, changed or removed as
/// the records, the attachments and the runs change, until the client
/// cancels. The log's last number is as of the agent's last change of state,
/// not of its last line: the log's own growth is read on `logs list`.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Civilization) -> Result<(), Failure> {
    let source = Listed {
        civilization,
        filter: &frame.filter,
    };
    stream::listing(scope, civilization, &[Kind::Agents, Kind::Tools], frame.count, &source, Frame::from)
    .await
}

/// The agents as the caller may list them now.
struct Listed<'a> {
    civilization: &'a Civilization,
    filter: &'a Filter,
}

impl Source for Listed<'_> {
    type Key = (String, u64);
    type Item = Agent;
    type Error = Failure;

    /// Every agent the caller may list that the filter lets through.
    fn read(&self) -> impl Future<Output = Result<Vec<((String, u64), Agent)>, Failure>> + Send {
        async move {
            let all = {
                let mut conn = self.civilization.store.acquire().await?;
                agents::all(&mut conn).await?
            };
            let states = self.civilization.live.agent_states().await;
            let listed: Vec<_> = all
                .iter()
                .map(|agent| (agent, states.get(&agent.id).copied().unwrap_or_default()))
                .filter(|(agent, state)| {
                    filter::agents::test(self.filter, agent, *state)
                })
                .collect();
            let ids: Vec<AgentId> = listed.iter().map(|(agent, _)| agent.id).collect();
            let counts = logs::counts(&self.civilization.store, &ids).await?;
            Ok(listed
                .into_iter()
                .map(|(agent, state)| {
                    let logs_index = counts.get(&agent.id).copied().unwrap_or(0);
                    ((agent.template.clone(), agent.index), agent.report(state.active, state.deployed, logs_index))
                })
                .collect())
        }
    }
}
