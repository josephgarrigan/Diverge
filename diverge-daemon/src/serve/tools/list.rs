//! Listing tools, and keeping the list.

use std::collections::HashMap;
use std::future::Future;

use diverge_sdk::daemon::endpoints::tools::list::client::request::{self, Filter};
use diverge_sdk::daemon::endpoints::tools::list::server::response::{Attached, Frame, Listed};
use diverge_sdk::daemon::grant::tools::Over;
use diverge_sdk::daemon::key;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{Loaded, RemoteLoaded, run_of};
use crate::daemon::{Daemon, Kind};
use crate::judge::{self, Standing, Who, filter};
use crate::serve::stream::{self, Source};
use crate::serve::reply;
use crate::store::{self, ToolId, agents, tools};

/// Send the list and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, daemon: &Daemon) {
    if let Err(error) = serve(&scope, frame, who, daemon).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// One `Forbidden` with no `list` grant at all; else every tool any
/// `list` grant reaches that the request's filter lets through, oldest
/// first, the first `count` of them, one frame each, then the word
/// that the list is whole — and from then on each tool added, changed
/// or removed as registrations and edits make tools and change which
/// agents have them, as tools are tagged and removed, and as their
/// containers start and stop, until the client cancels. Another
/// daemon's tool an agent's record lists is listed with this daemon's.
/// The agents and who has which tool are one load each for the whole
/// list, at every reading; a tool whose owning agent is gone is left
/// out.
///
/// The rules of the request's `arguments`:
///
/// 1. `false`: nothing more is asked of the caller, and no tool
///    listed carries its template's arguments.
/// 2. `true`, at the open: every tool the list shows now — reached
///    by a `list` grant and let through by the filter, whatever
///    `count` then keeps of them — must be reached by an `arguments`
///    grant as well. One that is not is the list's `Forbidden`, and
///    nothing is listed.
/// 3. `true`, kept open: a tool that comes to be shown later and is
///    reached by no `arguments` grant is not shown on this list at
///    all, since it is outside what this list may show; one already
///    shown that leaves that reach is removed from it.
async fn serve(scope: &ScopeHandle, frame: request::Frame, who: Who, daemon: &Daemon) -> Result<(), store::Error> {
    let standing = {
        let mut conn = daemon.store.acquire().await?;
        Standing::of(&mut conn, who).await?
    };
    let Some(standing) = standing else {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    };
    if !judge::tools::holds(&standing, Over::List) {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    }
    let source = Tools {
        daemon,
        standing: &standing,
        filter: &frame.filter,
        arguments: frame.arguments,
    };
    // Rule 2 of `arguments`.
    if frame.arguments && source.rows(true).await?.is_none() {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    }
    stream::listing(scope, daemon, &[Kind::Tools], frame.count, &source, Frame::from)
    .await
}

/// The tools as the caller may list them now.
struct Tools<'a> {
    daemon: &'a Daemon,
    standing: &'a Standing,
    filter: &'a Filter,
    /// Whether the request asked for the templates' arguments.
    arguments: bool,
}

impl Tools<'_> {
    /// The tools the list shows now, each as it reports it. With
    /// `strict`, `None` where the request's `arguments` is `true` and
    /// one of them is reached by no `arguments` grant: rule 2. Without
    /// it, such a one is left out: rule 3.
    async fn rows(&self, strict: bool) -> Result<Option<Vec<((String, key::Owner), Listed)>>, store::Error> {
        let (all, remote, rows, attached) = {
            let mut conn = self.daemon.store.acquire().await?;
            let all = tools::all(&mut conn).await?;
            let rows: HashMap<_, _> = agents::all(&mut conn).await?.into_iter().map(|agent| (agent.id, agent)).collect();
            let mut attached: HashMap<ToolId, Vec<Attached>> = HashMap::new();
            for hold in tools::holds::all(&mut conn).await? {
                if let Some(agent) = rows.get(&hold.agent) {
                    attached.entry(hold.tool).or_default().push(Attached {
                        agent: agent.key(),
                        declared: hold.declared,
                        listed: hold.listed,
                    });
                }
            }
            let remote = tools::remote_all(&mut conn).await?;
            (all, remote, rows, attached)
        };
        let runs: HashMap<_, _> = self
            .daemon
            .live
            .tool_runs()
            .await
            .into_iter()
            .map(|run| (run.id, run_of(&run)))
            .collect();
        let busy = self.daemon.live.busy_tools().await;
        let exposures = self.daemon.exposures.all_shown().await;
        let mut listed = Vec::new();
        for tool in &all {
            let Some(owner) = tool.owner(tool.owner_agent.and_then(|id| rows.get(&id))) else {
                continue;
            };
            let loaded = Loaded {
                owner,
                attached: attached.get(&tool.id).cloned().unwrap_or_default(),
                run: runs.get(&tool.id).cloned(),
                active: busy.contains(&tool.id),
            };
            let facts = loaded.facts(tool);
            if !judge::tools::over(self.standing, Over::List, &facts) || !filter::tools::test(self.filter, &facts) {
                continue;
            }
            if self.arguments && !judge::tools::over(self.standing, Over::Arguments, &facts) {
                if strict {
                    return Ok(None);
                }
                continue;
            }
            let key = (tool.template.clone(), loaded.owner.clone());
            let mut reported = loaded.report(tool, self.arguments);
            reported.exposures = exposures.get(&tool.id).cloned().unwrap_or_default();
            listed.push((key, reported));
        }
        // Another daemon's tools, which agents here list: what this
        // daemon knows of each, and no template whose arguments a
        // grant could keep back.
        for tool in &remote {
            let loaded = RemoteLoaded {
                owner: key::Owner::Daemon(tool.remote.clone()),
                attached: attached.get(&tool.id).cloned().unwrap_or_default(),
                deployed: runs.contains_key(&tool.id),
                active: busy.contains(&tool.id),
            };
            let facts = loaded.facts(tool);
            if !judge::tools::over(self.standing, Over::List, &facts) || !filter::tools::test(self.filter, &facts) {
                continue;
            }
            let key = (tool.template.clone(), loaded.owner.clone());
            listed.push((key, loaded.report(tool)));
        }
        Ok(Some(listed))
    }
}

impl Source for Tools<'_> {
    type Key = (String, key::Owner);
    type Item = Listed;
    type Error = store::Error;

    fn read(&self) -> impl Future<Output = Result<Vec<((String, key::Owner), Listed)>, store::Error>> + Send {
        async move { Ok(self.rows(false).await?.unwrap_or_default()) }
    }
}
