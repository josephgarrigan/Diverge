//! Editing an agent: a patch to its name, its own provider, its
//! own mounts and its tools — while its container runs, to its FUSE
//! mounts, and only by addition, and to its tools. Nothing of its
//! template's is reached.

use std::sync::Arc;

use diverge_sdk::daemon::endpoints::agents::edit::client::request::{self, Editable};
use diverge_sdk::daemon::endpoints::agents::edit::server::response::{Frame, ToolFailure};
use diverge_sdk::daemon::grant::agents::Over;
use diverge_sdk::daemon::grant::tools_templates::Attach;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::tools::{self, Change};
use super::state;
use crate::containers::{AgentRun, Key, Starting};
use crate::daemon::{Daemon, Kind};
use crate::judge::{self, Standing, Who};
use crate::serve::inner::{self, Checked, Mounted, Outcome, Which};
use crate::serve::reply;
use crate::store::agents::Agent;
use crate::store::{self, agents, agents_templates};

/// Answer the edit and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, daemon: &Arc<Daemon>) {
    let answer = match serve(frame, who, daemon).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// The edit, whole. The rules, in the order they are answered:
///
/// 1. **Held at all.** `Forbidden` where the caller holds no `edit`
///    grant over agents and no `attach` or `detach` grant over tool
///    templates: no patch of its could be allowed.
/// 2. `NotFound` for an agent that is none.
/// 3. **One at a time.** The agent's start lock is taken, and held to
///    the end: an edit and a start of one agent are made one after
///    the other, so that a start reads the agent's tools as an edit
///    left them and an edit finds the run a start left. Then the
///    run's edit lock, where it runs: two edits of one running agent
///    are made one after the other, the second patching what the
///    first persisted.
/// 4. **The patch, applied to the record as it is now.** One that
///    cannot be applied, or whose result is not an agent's editable
///    members, is the `patch` error.
/// 5. **Everything but the tools, first and whole** — the name, the
///    provider, the mounts: judged by `edit` over the agent, else
///    `Forbidden`, and made as [`others`] states. Where it is not
///    made — any answer of its but `Edited` — that is the edit's
///    answer, and nothing of the tools is touched. A patch that
///    changes nothing at all is judged the same way.
/// 6. **Then each tool, by itself**: every entry the patch takes, as
///    [`take`](tools::take) states, then every entry it adds, as
///    [`add`](tools::add) states, each judged by its own grant. One
///    that is refused or fails is left as it was; the rest are made.
/// 7. `Edited` where every one was made, else `PartlyEdited`, naming
///    each that was not, and why.
async fn serve(frame: request::Frame, who: Who, daemon: &Arc<Daemon>) -> Result<Frame, store::Error> {
    let (standing, id) = {
        let mut conn = daemon.store.acquire().await?;
        let Some(standing) = Standing::of(&mut conn, who).await? else {
            return Ok(Frame::Forbidden);
        };
        // Rule 1.
        let held = judge::agents::holds(&standing, Over::Edit)
            || judge::tools_templates::holds_attach(&standing, Attach::Attach)
            || judge::tools_templates::holds_attach(&standing, Attach::Detach);
        if !held {
            return Ok(Frame::Forbidden);
        }
        // Rule 2.
        let Some(agent) = agents::by_reference(&mut conn, &frame.agent, false).await? else {
            return Ok(Frame::NotFound);
        };
        (standing, agent.id)
    };
    // Rule 3.
    let _starting = Starting::hold(daemon, Key::Agent(id)).await;
    let run = daemon.live.agent_run(id).await;
    let locked = run.clone();
    let _edits = match &locked {
        Some(run) => Some(run.edits.lock().await),
        None => None,
    };
    // Rule 4.
    let agent = {
        let mut conn = daemon.store.acquire().await?;
        match agents::by_id(&mut conn, id, false).await? {
            Some(agent) => agent,
            None => return Ok(Frame::NotFound),
        }
    };
    let current = Editable {
        name: agent.name.clone(),
        provider: agent.provider.clone(),
        volume_mounts: agent.volume_mounts.clone(),
        fuse_file_mounts: agent.fuse_file_mounts.clone(),
        fuse_directory_mounts: agent.fuse_directory_mounts.clone(),
        tools: agent.tools.clone(),
    };
    let result = match inner::patched(&current, &frame.patch) {
        Ok(result) => result,
        Err(what) => return Ok(Frame::Error(reply::patch(&what))),
    };
    let state = state(daemon, agent.id).await;
    let (taken, added) = tools::changes(&current.tools, &result.tools);
    let other = result.name != current.name
        || result.provider != current.provider
        || result.volume_mounts != current.volume_mounts
        || result.fuse_file_mounts != current.fuse_file_mounts
        || result.fuse_directory_mounts != current.fuse_directory_mounts;
    // Rule 5.
    if other || (taken.is_empty() && added.is_empty()) {
        if !judge::agents::over(&standing, Over::Edit, &agent, state) {
            return Ok(Frame::Forbidden);
        }
        match others(daemon, &standing, &agent, run.as_ref(), current.clone(), result.clone()).await? {
            Frame::Edited => {}
            answer => return Ok(answer),
        }
    }
    // Rule 6.
    let change = Change {
        daemon,
        standing: &standing,
        agent: &agent,
        state,
        run: run.as_ref(),
    };
    let mut failed = Vec::new();
    for template in taken {
        let Some(listing) = current.tools.get(&template) else {
            continue;
        };
        if let Err(reason) = tools::take(&change, &template, listing).await {
            failed.push(ToolFailure { template, reason });
        }
    }
    for (template, listing) in added {
        // An entry whose taking failed is as it was: its new value is
        // not added beside the old.
        if failed.iter().any(|failure| failure.template == template) {
            continue;
        }
        if let Err(reason) = tools::add(&change, &template, &listing).await {
            failed.push(ToolFailure { template, reason });
        }
    }
    // Rule 7.
    Ok(if failed.is_empty() { Frame::Edited } else { Frame::PartlyEdited { failed } })
}

/// Everything of an edit but the tools: the name, the provider and the
/// mounts, from `current` to `result`, for an agent the caller may
/// edit. `Active` for a result that, while the agent's
/// container runs, differs in anything but FUSE mounts added — the
/// name, the provider, the volume mounts, a FUSE mount removed,
/// replaced or reordered; the error for a provider that is not
/// there, a provider named beside a template that names one, or
/// volumes named with no provider in effect — see
/// [`pin`](inner::pin); `InUse` for a
/// name another agent has; else the agent as the result states,
/// whole or not at all.
///
/// The rules while the container runs:
///
/// 1. The result may differ from the record only by FUSE mounts
///    appended to either list; anything else is `Active`, nothing
///    changed. No addition is `Edited`, nothing done.
/// 2. The additions are checked as a create's mounts are — the
///    providers on record, the volumes listed, the grants, the
///    capabilities — before anything is opened.
/// 3. The transaction is let go with nothing written, and each
///    addition in order — the files, then the directories — is served
///    and asked of the agent's provider, which is waited for: see
///    [`runtime_mount`](inner::runtime_mount).
/// 4. What the provider mounted is what persists: the record's lists
///    with every addition made, written in a transaction of their
///    own. The first addition refused or failed ends the edit with
///    the `mount` error, or the daemon's own, after what was made
///    before it is persisted; every addition made is `Edited`.
async fn others(daemon: &Arc<Daemon>, standing: &Standing, agent: &Agent, run: Option<&Arc<AgentRun>>, current: Editable, result: Editable) -> Result<Frame, store::Error> {
    let mut tx = daemon.store.begin().await?;
    // The row locked for the write: the record was read under the
    // start lock, which every edit and every start of the agent holds.
    if agents::by_id(&mut tx, agent.id, true).await?.is_none() {
        return Ok(Frame::NotFound);
    }
    let Some(template) = agents_templates::by_id(&mut tx, &agent.template, false).await? else {
        return Ok(Frame::Error(reply::failure(&"the agent's template is none the daemon has")));
    };
    let run = run.cloned();
    let mounts_changed = result.provider != current.provider
        || result.volume_mounts != current.volume_mounts
        || result.fuse_file_mounts != current.fuse_file_mounts
        || result.fuse_directory_mounts != current.fuse_directory_mounts;
    let added = match &run {
        None => None,
        Some(_) => {
            if result.name != current.name || result.provider != current.provider || result.volume_mounts != current.volume_mounts {
                return Ok(Frame::Active);
            }
            match inner::additions(&current.fuse_file_mounts, &result.fuse_file_mounts, &current.fuse_directory_mounts, &result.fuse_directory_mounts) {
                Some(added) => Some(added),
                None => return Ok(Frame::Active),
            }
        }
    };
    // What the result names is the agent's own, beside the template's.
    let pin = match inner::pin(template.template.provider.as_ref(), result.provider.as_ref(), &result.volume_mounts) {
        Ok(pin) => pin,
        Err(why) => return Ok(Frame::Error(reply::failure(&why))),
    };
    if mounts_changed {
        match inner::providers(&mut tx, pin.as_ref(), &result.fuse_file_mounts, &result.fuse_directory_mounts).await? {
            Checked::Ok(()) => {}
            Checked::Error(error) => return Ok(Frame::Error(reply::failure(&error))),
        }
        match inner::mounts(&mut tx, Some(standing), daemon, pin.as_ref(), &result.fuse_file_mounts, &result.fuse_directory_mounts).await? {
            Mounted::Ok => {}
            Mounted::Forbidden => return Ok(Frame::Forbidden),
            Mounted::Error(error) => return Ok(Frame::Error(reply::failure(&error))),
            Mounted::Unsupported(what) => return Ok(Frame::Error(reply::unsupported(&what))),
        }
    }
    let Some((run, (files, directories))) = run.zip(added) else {
        // Not running: the result is the agent, whole or not at all.
        let columns = agents::Columns {
            name: result.name,
            provider: result.provider,
            volume_mounts: result.volume_mounts,
            fuse_file_mounts: result.fuse_file_mounts,
            fuse_directory_mounts: result.fuse_directory_mounts,
        };
        if let agents::Updated::InUse = agents::update(&mut tx, agent.id, &columns).await? {
            return Ok(Frame::InUse);
        }
        tx.commit().await?;
        daemon.live.changed(Kind::Agents);
        daemon.live.changed(Kind::Volumes);
        return Ok(Frame::Edited);
    };
    if files.is_empty() && directories.is_empty() {
        return Ok(Frame::Edited);
    }
    // Nothing is written yet; the provider is waited for with no
    // transaction open.
    drop(tx);
    let mut made_files = current.fuse_file_mounts;
    let mut made_directories = current.fuse_directory_mounts;
    let mut made = 0usize;
    let mut failure = None;
    for (mount, directory) in files.iter().map(|mount| (mount, false)).chain(directories.iter().map(|mount| (mount, true))) {
        match inner::runtime_mount(daemon, &run.mounts, Which::Agent(&run.handle), mount, directory).await {
            Outcome::Mounted => {
                made += 1;
                if directory {
                    made_directories.push(mount.clone());
                } else {
                    made_files.push(mount.clone());
                }
            }
            Outcome::Refused(refusal) => {
                failure = Some(Frame::Error(reply::mount(&refusal)));
                break;
            }
            Outcome::Failed(what) => {
                failure = Some(Frame::Error(reply::failure(&what)));
                break;
            }
        }
    }
    if made > 0 {
        let mut tx = daemon.store.begin().await?;
        let columns = agents::Columns {
            name: current.name,
            provider: current.provider,
            volume_mounts: current.volume_mounts,
            fuse_file_mounts: made_files,
            fuse_directory_mounts: made_directories,
        };
        if let agents::Updated::InUse = agents::update(&mut tx, agent.id, &columns).await? {
            return Ok(Frame::InUse);
        }
        tx.commit().await?;
        daemon.live.changed(Kind::Agents);
        daemon.live.changed(Kind::Volumes);
    }
    Ok(failure.unwrap_or(Frame::Edited))
}
