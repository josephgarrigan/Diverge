//! Giving an agent a tool, and taking one: each change an edit makes
//! to an agent's `tools`, made by itself.

use std::collections::BTreeMap;
use std::sync::Arc;

use diverge_sdk::daemon::endpoints::agents::edit::client::request::Listing;
use diverge_sdk::daemon::endpoints::agents::edit::server::response::ToolRefusal;
use diverge_sdk::daemon::grant::daemons::Over as DaemonsOver;
use diverge_sdk::daemon::grant::tools_templates::Attach;
use diverge_sdk::daemon::lifecycle::Cause;
use diverge_sdk::daemon::reference::Remote;

use crate::containers::deploy::{self, Mounted};
use crate::containers::mcp::Kind as Served;
use crate::containers::{self, AgentRun, ToolKey, eager, images, tool_log};
use crate::daemon::{Daemon, Kind};
use crate::judge::tools_templates::Attached;
use crate::judge::{self, AgentState, Standing};
use crate::serve::reply;
use crate::store::agents::Agent;
use crate::store::{self, tools, tools_templates};

/// What a patch makes of an agent's `tools`: the keys taken, and the
/// entries added, in the order of their keys. An entry whose value
/// changed is both: taken as it was, and added as it is.
pub fn changes(current: &BTreeMap<String, Listing>, result: &BTreeMap<String, Listing>) -> (Vec<String>, Vec<(String, Listing)>) {
    let taken = current.iter().filter(|(template, listing)| result.get(*template) != Some(*listing)).map(|(template, _)| template.clone()).collect();
    let added = result
        .iter()
        .filter(|(template, listing)| current.get(*template) != Some(*listing))
        .map(|(template, listing)| (template.clone(), listing.clone()))
        .collect();
    (taken, added)
}

/// Who asks, of which agent, and its run if its container is up: what
/// every change is made against.
pub struct Change<'a> {
    /// The daemon.
    pub daemon: &'a Arc<Daemon>,
    /// Who asks.
    pub standing: &'a Standing,
    /// The agent.
    pub agent: &'a Agent,
    /// Whether it is active and deployed, as the grants read it.
    pub state: AgentState,
    /// Its run, while its container is up.
    pub run: Option<&'a Arc<AgentRun>>,
}

/// A store's failure, as one change's.
fn failed(error: store::Error) -> ToolRefusal {
    ToolRefusal::Error(reply::failure(&error))
}

/// Take the tool of `template`, which the agent's record lists as
/// `listing`, from it. The rules:
///
/// 1. **Judged by one grant.** The caller holds `detach` over the
///    template and the agent together, else `forbidden`: see
///    [`attach`](judge::tools_templates::attach). A template that is
///    on record no more is judged by its id alone.
/// 2. **Not while the agent is in it.** A running agent with a call or
///    a read unanswered in the tool is `active`, and nothing is
///    changed. From the moment the taking is allowed until it is made
///    or fails, the tool admits no new call of the agent's.
/// 3. **Listed no more, and reaped.** Under the template's lock the
///    listing is cleared, and the tool removed if nothing has it any
///    more: see [`reap`](containers::reap). A tool the agent's program
///    declares is the agent's still.
/// 4. **Served no more.** A running agent that has the tool no more is
///    served it no more from then, told its tool list changed, lets
///    its hold on the tool go, and its session in the tool is closed.
///    One whose program declares it is served it as before.
pub async fn take(change: &Change<'_>, template: &str, listing: &Listing) -> Result<(), ToolRefusal> {
    let Change { daemon, standing, agent, state, run } = change;
    // Rule 1.
    let (record, tool) = {
        let mut conn = daemon.store.acquire().await.map_err(failed)?;
        let record = match listing {
            Listing::Here(_) => tools_templates::by_id(&mut conn, template, false).await.map_err(failed)?,
            Listing::Remote(_) => None,
        };
        let tool = tools::listed(&mut conn, agent.id, template).await.map_err(failed)?;
        (record, tool)
    };
    let judged = match &record {
        Some(record) => Attached::Here { record, in_use: true },
        None => Attached::Remote(template),
    };
    if !judge::tools_templates::attach(standing, Attach::Detach, judged, agent, *state) {
        return Err(ToolRefusal::Forbidden);
    }
    let Some(tool) = tool else {
        // Listed by nothing on record: nothing to take.
        return Ok(());
    };
    // Rule 2.
    if let Some(run) = run
        && !run.served.lock().await.leave(tool)
    {
        return Err(ToolRefusal::Active);
    }
    // Rule 3.
    let made = async {
        let mut tx = daemon.store.begin().await?;
        tools::lock(&mut tx, template).await?;
        tools::holds::unlist(&mut tx, tool, agent.id).await?;
        let reaped = containers::reap(daemon, &mut tx, std::slice::from_ref(&template.to_string())).await?;
        tx.commit().await?;
        Ok::<_, store::Error>(reaped)
    }
    .await;
    let reaped = match made {
        Ok(reaped) => reaped,
        Err(error) => {
            if let Some(run) = run {
                run.served.lock().await.stay(tool);
            }
            return Err(failed(error));
        }
    };
    // Rule 4.
    if let Some(run) = run
        && containers::unlisted(daemon, run, tool).await
        && let Some(served) = daemon.live.tool_run(tool).await
    {
        tool_log::close_session(&served, &run.attestation);
        tool_log::end_session(&served, &run.attestation).await;
    }
    let gone = reaped.contains(&tool);
    containers::gone(daemon, reaped).await;
    if !gone {
        eager::held(daemon, tool, Cause::Attachment).await;
        crate::exposures::sync(daemon).await;
    }
    daemon.live.changed(Kind::Agents);
    daemon.live.changed(Kind::Tools);
    Ok(())
}

/// Give the agent the tool of `template`, as `listing` says where it
/// is. The rules:
///
/// 1. **Judged by one grant.** The caller holds `attach` over the
///    template and the agent together, else `forbidden`: see
///    [`attach`](judge::tools_templates::attach). Another daemon's
///    tool takes `relay` over that daemon's record as well.
/// 2. **A template the daemon has.** A tool of this daemon's is made
///    from a tool template on record, else `not_found`; and the
///    template is held to what a program's declaration of it is —
///    see [`holds`](deploy::holds) — else the error. Another daemon's
///    is on a daemon this one has a record of, else `not_found`.
/// 3. **The tool found, or made, and listed**, under the template's
///    lock: whose it is, is its image's scope's to say — this agent's,
///    or nobody's in particular. Another daemon's is found or made by
///    its template and its place.
/// 4. **Exposed.** What the tool exposes is opened as its template
///    says, and one that is not open is the error.
/// 5. **Deployed before it is served**, on an agent whose container is
///    up: the agent holds the tool as it holds every tool it is
///    served, the tool's run is found or started and waited for — an
///    agent's own tool that mounts its files against the agent's
///    container, another daemon's by this daemon's connect to it — and
///    then the agent is served it, named by its server, which tells
///    the agent its tool list changed. On an agent whose container is
///    down nothing is deployed: its next start deploys what it lists.
/// 6. **All of it, or none.** A change that fails after the tool was
///    listed is undone: listed no more, and the tool removed where
///    nothing else has it.
pub async fn add(change: &Change<'_>, template: &str, listing: &Listing) -> Result<(), ToolRefusal> {
    let Change { daemon, standing, agent, state, run } = change;
    let (tool, kind) = match listing {
        Listing::Here(_) => here(change, template).await?,
        Listing::Remote(remote) => there(change, template, remote).await?,
    };
    let _ = (standing, state);
    // Rule 4.
    crate::exposures::sync(daemon).await;
    if let Err(why) = daemon.exposures.green(tool).await {
        undo(change, template, tool).await;
        return Err(ToolRefusal::Error(reply::failure(&why)));
    }
    if kind == Served::Eager {
        eager::held(daemon, tool, Cause::Attachment).await;
    }
    // Rule 5.
    if let Some(run) = run {
        containers::hold(daemon, run, tool).await;
        let deployed = deploy::one(daemon, tool, kind, &Mounted::of(run), Cause::Attachment).await;
        let served = match deployed {
            Ok(()) => daemon.live.tool_run(tool).await.ok_or_else(|| "the tool's run ended as it started".to_string()),
            Err(error) => Err(error.to_string()),
        };
        match served {
            Ok(served) => containers::listed(run, tool, template, kind, &served).await,
            Err(why) => {
                // Rule 6.
                containers::unhold(daemon, run, tool).await;
                undo(change, template, tool).await;
                return Err(ToolRefusal::Error(reply::failure(&why)));
            }
        }
    }
    daemon.live.changed(Kind::Agents);
    daemon.live.changed(Kind::Tools);
    let _ = agent;
    Ok(())
}

/// Rules 1 to 3 of [`add`], for a tool of this daemon's: the tool
/// listed, and what it is.
async fn here(change: &Change<'_>, template: &str) -> Result<(ToolKey, Served), ToolRefusal> {
    let Change { daemon, standing, agent, state, .. } = change;
    // Rule 2.
    let (record, in_use) = {
        let mut conn = daemon.store.acquire().await.map_err(failed)?;
        let Some(record) = tools_templates::by_id(&mut conn, template, false).await.map_err(failed)? else {
            return Err(ToolRefusal::NotFound);
        };
        let in_use = store::in_use::tools_templates(&mut conn).await.map_err(failed)?.contains(template);
        (record, in_use)
    };
    // Rule 1.
    if !judge::tools_templates::attach(standing, Attach::Attach, Attached::Here { record: &record, in_use }, agent, *state) {
        return Err(ToolRefusal::Forbidden);
    }
    // Rule 2.
    let document = match images::document(daemon, &record.template.image).await.map_err(failed)? {
        Ok(document) => document,
        Err(why) => return Err(ToolRefusal::Error(reply::failure(&why))),
    };
    let document = match deploy::holds(&record.template, document) {
        Ok(document) => document,
        Err(why) => return Err(ToolRefusal::Error(reply::failure(&why))),
    };
    // Rule 3.
    let listed = async {
        let mut tx = daemon.store.begin().await?;
        tools::lock(&mut tx, template).await?;
        if tools_templates::by_id(&mut tx, template, false).await?.is_none() {
            return Ok(Err(ToolRefusal::NotFound));
        }
        let tool = tools::find_or_create(
            &mut tx,
            &tools::Had {
                template,
                scope: document.scope,
                agent: agent.id,
                creator: &standing.creator,
            },
        )
        .await?;
        tools::holds::list(&mut tx, tool.id, agent.id).await?;
        if let Some(why) = crate::exposures::conflicts(&mut tx, &[tool.id]).await? {
            return Ok(Err(ToolRefusal::Error(reply::failure(&why))));
        }
        tx.commit().await?;
        Ok::<_, store::Error>(Ok((tool.id, Served::of(&tool))))
    }
    .await;
    listed.map_err(failed)?
}

/// Rules 1 to 3 of [`add`], for another daemon's tool: the tool
/// listed.
async fn there(change: &Change<'_>, template: &str, remote: &Remote) -> Result<(ToolKey, Served), ToolRefusal> {
    let Change { daemon, standing, agent, state, .. } = change;
    // Rule 2.
    let record = {
        let mut conn = daemon.store.acquire().await.map_err(failed)?;
        store::daemons::by_id(&mut conn, remote.daemon, false).await.map_err(failed)?
    };
    let Some(record) = record else {
        return Err(ToolRefusal::NotFound);
    };
    // Rule 1.
    let reported = record.report(daemon.live.is_daemon_connected(record.id).await);
    if !judge::tools_templates::attach(standing, Attach::Attach, Attached::Remote(template), agent, *state) || !judge::daemons::over(standing, DaemonsOver::Relay, &reported) {
        return Err(ToolRefusal::Forbidden);
    }
    // Rule 3.
    let listed = async {
        let mut tx = daemon.store.begin().await?;
        tools::lock(&mut tx, template).await?;
        let tool = tools::remote_find_or_create(&mut tx, template, remote, &standing.creator).await?;
        tools::holds::list(&mut tx, tool.id, agent.id).await?;
        tx.commit().await?;
        Ok::<_, store::Error>(tool.id)
    }
    .await;
    Ok((listed.map_err(failed)?, Served::Remote))
}

/// Rule 6 of [`add`]: the tool listed no more, and removed where
/// nothing else has it. A store that cannot be written leaves the
/// listing, which the agent's next start deploys or fails on.
async fn undo(change: &Change<'_>, template: &str, tool: ToolKey) {
    let Change { daemon, agent, .. } = change;
    let undone = async {
        let mut tx = daemon.store.begin().await?;
        tools::lock(&mut tx, template).await?;
        tools::holds::unlist(&mut tx, tool, agent.id).await?;
        let reaped = containers::reap(daemon, &mut tx, std::slice::from_ref(&template.to_string())).await?;
        tx.commit().await?;
        Ok::<_, store::Error>(reaped)
    }
    .await;
    let Ok(reaped) = undone else {
        return;
    };
    let gone = reaped.contains(&tool);
    containers::gone(daemon, reaped).await;
    if !gone {
        eager::held(daemon, tool, Cause::Attachment).await;
        crate::exposures::sync(daemon).await;
    }
}
