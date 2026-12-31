//! Listing tools, and keeping the list.

use std::collections::HashMap;
use std::future::Future;

use diverge_sdk::civilization::endpoints::tools::list::client::request::{self, Filter};
use diverge_sdk::civilization::endpoints::tools::list::server::response::{Frame, Listed};
use diverge_sdk::civilization::key;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{Loaded, run_of};
use crate::civilization::{Civilization, Kind};
use crate::judge::filter;
use crate::serve::stream::{self, Source};
use crate::serve::reply;
use crate::store::{self, ToolId, agents, tools};

/// Send the list and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// Every tool the request's filter lets through, oldest first, the first
/// `count` of them, one frame each, then the word that the list is whole
/// — and from then on each tool added, changed or removed as tools are
/// made, as agents come to have them and have them no more, as tools are
/// tagged and removed, and as their containers start and
/// stop, until the client cancels. The agents and who has which tool are
/// one load each for the whole list, at every reading; a tool whose
/// owning agent is gone is left out. Where the request's `arguments` is
/// `true` each tool listed carries its template's arguments: whoever may
/// see the tool may see them.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Civilization) -> Result<(), store::Error> {
    let source = Tools {
        civilization,
        filter: &frame.filter,
        arguments: frame.arguments,
    };
    stream::listing(scope, civilization, &[Kind::Tools], frame.count, &source, Frame::from)
    .await
}

/// The tools as the caller may list them now.
struct Tools<'a> {
    civilization: &'a Civilization,
    filter: &'a Filter,
    /// Whether the request asked for the templates' arguments.
    arguments: bool,
}

impl Source for Tools<'_> {
    type Key = (String, key::Owner);
    type Item = Listed;
    type Error = store::Error;

    fn read(&self) -> impl Future<Output = Result<Vec<((String, key::Owner), Listed)>, store::Error>> + Send {
        async move {
            let (all, rows, had) = {
                let mut conn = self.civilization.store.acquire().await?;
                let all = tools::all(&mut conn).await?;
                let rows: HashMap<_, _> = agents::all(&mut conn).await?.into_iter().map(|agent| (agent.id, agent)).collect();
                let mut had: HashMap<ToolId, Vec<key::Agent>> = HashMap::new();
                for hold in tools::holds::all(&mut conn).await? {
                    if let Some(agent) = rows.get(&hold.agent) {
                        had.entry(hold.tool).or_default().push(agent.key());
                    }
                }
                (all, rows, had)
            };
            let runs: HashMap<_, _> = self
                .civilization
                .live
                .tool_runs()
                .await
                .into_iter()
                .map(|run| (run.id, run_of(&run)))
                .collect();
            let busy = self.civilization.live.busy_tools().await;
            let exposures = self.civilization.exposures.all_shown().await;
            let mut listed = Vec::new();
            for tool in &all {
                let Some(owner) = tool.owner(tool.owner_agent.and_then(|id| rows.get(&id))) else {
                    continue;
                };
                let loaded = Loaded {
                    owner,
                    agents: had.get(&tool.id).cloned().unwrap_or_default(),
                    run: runs.get(&tool.id).cloned(),
                    active: busy.contains(&tool.id),
                };
                let facts = loaded.facts(tool);
                if !filter::tools::test(self.filter, &facts) {
                    continue;
                }
                let key = (tool.template.clone(), loaded.owner.clone());
                let mut reported = loaded.report(tool, self.arguments);
                reported.exposures = exposures.get(&tool.id).cloned().unwrap_or_default();
                listed.push((key, reported));
            }
            Ok(listed)
        }
    }
}
