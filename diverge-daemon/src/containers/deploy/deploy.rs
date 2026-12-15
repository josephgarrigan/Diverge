//! Deploying every dependency, at once: each on record under its
//! owner, the agent's own lazy tools started, the shared lazy tools
//! served idle, the eager tools kept.

use std::collections::HashSet;
use std::sync::Arc;

use diverge_sdk::shared::mcp::attestation;
use diverge_sdk::daemon::creator::{self, Creator};
use diverge_sdk::daemon::lifecycle::Cause;
use diverge_sdk::daemon::endpoints::tools::templates::Template;
use diverge_sdk::shared::containers::info::{self, Mode, Scope};
use diverge_sdk::shared::error::Error;
use futures_util::future;

use super::{Mounted, tool};
use crate::containers::answerers::Answerer;
use crate::containers::images;
use crate::containers::lifecycle::End;
use crate::containers::eager;
use crate::containers::mcp::{How, Kind as ServedKind};
use crate::containers::{Key, ToolKey, reap, stop};
use crate::daemon::{Daemon, Kind};
use crate::serve::inner::{self, Checked, Mounted as Checks};
use crate::store::agents;
use crate::store::tools::{self, Tool};
use crate::store::{AgentId, hash, tools_templates};

/// Deploy every template for the agent `answerer` answers for, whose
/// container runs under `id` on the answerer's provider.
///
/// The rules:
///
/// 1. Every template is checked before anything is recorded or
///    started: one declared twice — one id twice — one that names a
///    mount under a scope that is not `instance`, and one whose
///    image has no document the daemon can read, or an agent's, is
///    refused.
/// 2. In one transaction: every template's body on record, every
///    tool of it under the owner its `scope` names — the agent
///    itself, its agent template, or nobody — made or found made, the
///    agent attached to each as of now, and detached from every tool
///    it no longer declares. With the records written, the agent's
///    setup is past its registration: from here it holds every tool
///    it is served, those just declared among them — see
///    [`Holding`](crate::containers::Holding) — until its start is
///    over, or fails.
/// 3. A lazy tool whose scope is `instance` is the agent's own:
///    every one is deployed now, at once, in a task of its own, waited
///    for (see [`start_all`]), and served to the agent under its
///    template's id once every one is up. One that mounts the agent's
///    files is deployed against this container, a run of it left from
///    an earlier one stopped first; one that mounts nothing and is
///    still up is left as it is. A registration cancelled midway
///    orphans none.
/// 4. An eager tool is kept up, its attachments read anew, and its run
///    waited for — live already, or its supervisor's next start up —
///    every one at once, and served the same way.
/// 5. A lazy tool whose scope is `template` is many
///    agents': it is served here, and deployed with every other tool
///    the agent is served as soon as the registration is answered —
///    see [`served`](super::served), which the agent's start runs —
///    its failure failing the start as any other's does.
/// 6. Every tool the agent left is told its attachments changed; one
///    the leaving left nothing to keep — see
///    [`delete_unkept`](tools::delete_unkept) — is removed
///    in the transaction of rule 2, and retired.
///
/// What is deployed here is held and undeployed afterwards as every
/// tool is: an agent that goes on to sit idle may find a tool of its
/// own gone down, and the next message for it brings it back before
/// it is delivered.
///
/// A tool container asking, an agent gone, a store that refuses the
/// records, no provider to run on, a path of the agent's that cannot
/// be served, a provider that will not run one — every candidate
/// tried — or an eager tool whose start fails, is the error, naming
/// the dependency by its id where there is one, and every tool
/// started under rule 3 that mounts the agent's files is stopped.
pub async fn deploy(answerer: &Answerer, id: String, templates: Vec<Template>) -> Result<(), Error> {
    let (Key::Agent(agent), Some(attestation::Caller::Agent(caller))) = (answerer.key, &answerer.caller) else {
        return Err(error("", "a tool container declares no dependencies"));
    };
    let creator = Creator::Agent(creator::Agent {
        template: caller.key.template.clone(),
        index: caller.key.index,
        name: caller.key.name.clone(),
    });
    let daemon = &answerer.daemon;
    let row = {
        let mut conn = daemon.store.acquire().await.map_err(|failure| error("", &failure.to_string()))?;
        agents::by_id(&mut conn, agent, false).await.map_err(|failure| error("", &failure.to_string()))?
    };
    if row.is_none() {
        return Err(error("", "the agent is gone"));
    }
    let mut declared = Vec::with_capacity(templates.len());
    let mut ids = HashSet::new();
    for template in templates {
        let template_id = hash::template_id(&template.hashed()).map_err(|failure| error("", &failure.to_string()))?;
        if !ids.insert(template_id.clone()) {
            return Err(error(&template_id, "declared twice"));
        }
        declared.push((template_id, template));
    }
    // Every dependency's image has a document, found as
    // `images::document` finds it and left on record: asked of all of
    // them at once, since no one's answer bears on another's. The
    // first, in the order declared, that has none, or whose document
    // will not do, refuses the declaration before anything is
    // recorded or started.
    let documents = future::join_all(declared.iter().map(|(_, template)| images::document(daemon, &template.image))).await;
    let mut held = Vec::with_capacity(declared.len());
    for ((template_id, template), document) in declared.into_iter().zip(documents) {
        let document = match document {
            Ok(Ok(document)) => document,
            Ok(Err(reason)) => return Err(error(&template_id, &reason)),
            Err(failure) => return Err(error(&template_id, &failure.to_string())),
        };
        let document = match holds(&template, document) {
            Ok(document) => document,
            Err(reason) => return Err(error(&template_id, &reason)),
        };
        held.push((template_id, template, document));
    }
    let declared = held;
    let (tools, left, removed) = record(daemon, agent, &creator, &declared)
        .await
        .map_err(|reason| error("", &reason))?;
    // Rule 6: what the registration left nothing has is gone.
    let left: Vec<ToolKey> = left.into_iter().filter(|id| !removed.contains(id)).collect();
    reap::gone(daemon, removed).await;
    // The attachments are written: what the declared tools expose is
    // wanted from now, and what a tool left undeclared exposed is
    // not. Made so before anything is started: what was left is ended
    // first, so a tool declared at the place of one left has it. A
    // declared tool with an exposure that is not open has failed, as
    // one that does not start has, and refuses the registration.
    crate::exposures::sync(daemon).await;
    for tool in &tools {
        if let Err(why) = daemon.exposures.green(tool.id).await {
            return Err(error(&tool.template, &why));
        }
    }
    // Rule 2: past the registration, the agent holds its tools.
    let keys: Vec<ToolKey> = tools.iter().map(|tool| tool.id).collect();
    answerer.holding.begin(daemon, &answerer.served, &keys).await;
    let mounted = Mounted {
        provider: answerer.provider.clone(),
        container: id,
        files: Arc::clone(&answerer.files),
        touched: answerer.touched.clone(),
    };
    let own: Vec<Tool> = tools.iter().filter(|tool| tool.own()).cloned().collect();
    let owned: Vec<ToolKey> = own.iter().map(|tool| tool.id).collect();
    match tokio::spawn(start_all(Arc::clone(daemon), mounted, own)).await {
        Ok(Ok(())) => {}
        Ok(Err((template_id, reason))) => return Err(error(&template_id, &reason)),
        Err(failure) => return Err(error("", &failure.to_string())),
    }
    // Rule 4: each told to read its attachments, then every one
    // waited for at once; the first that is not up, in the order
    // declared, is the error.
    let eager: Vec<&Tool> = tools.iter().filter(|tool| tool.is_eager()).collect();
    for tool in &eager {
        eager::held(daemon, tool.id, Cause::Registration).await;
    }
    let up = future::join_all(eager.iter().map(|tool| eager::up(daemon, tool.id))).await;
    if let Some((tool, reason)) = eager.iter().zip(up).find_map(|(tool, up)| up.err().map(|reason| (tool, reason))) {
        stop::stop_mounted(daemon, &owned, End::Expected).await;
        return Err(error(&tool.template, &reason));
    }
    let kept: Vec<ToolKey> = eager.iter().map(|tool| tool.id).collect();
    for id in left {
        eager::held(daemon, id, Cause::Attachment).await;
    }
    *answerer.kept.lock().await = Some(kept);
    // Served as declared: the agent's own lazy tools were deployed
    // above, its eager ones are up, and a lazy tool it shares is
    // deployed by the agent's start as soon as this is answered. What
    // an earlier registration of this run declared and this one does
    // not is declared no more; what the agent's record lists stays.
    // In the order the agent came to have them, whichever way: a
    // tool its record lists and one its program declares take their
    // numbers, where they share a name, in the same order at every
    // run.
    let order: Vec<ToolKey> = {
        let mut conn = daemon.store.acquire().await.map_err(|failure| error("", &failure.to_string()))?;
        let holds = tools::holds::of_agent(&mut conn, agent).await.map_err(|failure| error("", &failure.to_string()))?;
        holds.into_iter().map(|hold| hold.tool).collect()
    };
    let mut served = answerer.served.lock().await;
    served.undeclare_except(&keys);
    for tool in &tools {
        served.insert(tool.id, &tool.template, ServedKind::of(tool), How::Declared);
    }
    served.arrange(&order);
    daemon.live.changed(Kind::Tools);
    Ok(())
}

/// Whether a declaration is one the daemon deploys, by its image's
/// document: the image's own, a tool's, where it is. The
/// rules, in order:
///
/// 1. **The image is a tool's.** An agent's image is no dependency.
///    Any tool's image is one, whether a tool template of it was
///    made by hand already or not: the declaration and the template
///    made by hand are the one template.
/// 2. **A mount is a lazy tool's of one agent.** A declaration that
///    names a mount of the agent's files or directories is of an image
///    whose `mode` is `lazy` and whose `scope` is `instance`: of any
///    other there is no one agent whose files they are, or no run of
///    its that the tool's run is.
/// 3. **What the image needs and what the declaration adds is a
///    limit**: neither sum is past what one can say.
/// 4. **A provider only with volume mounts**, as a daemon's own
///    templates: see [`anchored`](inner::anchored). A provider and a
///    volume mount are an image's of any mode and scope.
///
/// The reason it is not, in a sentence.
pub fn holds(template: &Template, document: info::Document) -> Result<info::Tool, String> {
    // Rule 1.
    let document = match document {
        info::Document::Tool(document) => document,
        info::Document::Agent(_) => return Err("the image's document is an agent's, and a tool is made from a tool's image".to_string()),
    };
    // Rule 2.
    if template.agent_mounts() && !(document.mode == Mode::Lazy && document.scope == Scope::Instance) {
        return Err("a tool mounts the agent's files only where its image's mode is `lazy` and its scope is `instance`".to_string());
    }
    // Rule 3.
    document.memory.checked_add(template.extra_memory).ok_or("the image's memory and the template's extra_memory are together more than a limit can be")?;
    document.disk.checked_add(template.extra_disk).ok_or("the image's disk and the template's extra_disk are together more than a limit can be")?;
    // Rule 4.
    if let Some(why) = inner::anchored(template.provider.as_ref()) {
        return Err(why);
    }
    Ok(document)
}

/// Every lazy tool of the agent's own deployed at once, all in the one
/// task, against the agent's container `mounted`. The rules:
///
/// 1. **A tool that mounts the agent's files** is deployed against
///    this container: a run of it still live — left from the agent's
///    earlier container, whose paths it mounts — is stopped first,
///    since a row has one run.
/// 2. **A tool that mounts nothing** and is still up is left as it
///    is; one that is down is deployed alone.
/// 3. **The first that could not be deployed is the error** — its
///    template's id and the reason — and every one deployed here
///    that mounts the agent's files is stopped, since the agent's
///    start fails with it.
async fn start_all(daemon: Arc<Daemon>, mounted: Mounted, own: Vec<Tool>) -> Result<(), (String, String)> {
    let started = future::join_all(own.iter().map(|one| async {
        let outcome = if one.declared.agent_mounts() {
            // Rule 1.
            if let Some(stale) = daemon.live.tool_run(one.id).await {
                stop::stop_dependencies(&daemon, vec![stale], End::Expected).await;
            }
            tool(&daemon, one, Some(mounted.clone()), Cause::Registration).await
        } else {
            // Rule 2.
            tool(&daemon, one, None, Cause::Registration).await
        };
        (one.template.clone(), outcome.map(|_| ()).map_err(|error| error.to_string()))
    }))
    .await;
    // Rule 3.
    let failed = started.into_iter().find_map(|(template_id, outcome)| outcome.err().map(|reason| (template_id, reason)));
    if let Some(failed) = failed {
        let ids: Vec<ToolKey> = own.iter().map(|one| one.id).collect();
        stop::stop_mounted(&daemon, &ids, End::Expected).await;
        return Err(failed);
    }
    Ok(())
}

/// Every declared template on record — its body, and its tool under
/// the agent's owner, made by this registration or found made — the
/// agent attached to each, as of now, and detached from every tool it
/// did not declare this time, in one transaction. The tools, in the
/// order declared, the tools left, and those of the left that were
/// removed for having nothing to keep them. The reason the store
/// refused, in a sentence.
///
/// What a template names of a provider and of volumes is checked in
/// that transaction, before the template is written, since no create
/// ever checked it. The rules:
///
/// 1. The provider, and the provider of every FUSE mount, is on
///    record, its row held shared until the commit: a delete of it
///    waits, and then finds the attachment written here.
/// 2. Every volume named is one its provider lists now, served as its
///    mount asks; every `overlay_disk` is stated as its mode takes;
///    a mount of a volume on another daemon names a record there is.
/// 3. No grant is asked: no standing is judged. A declaration is its
///    image's, and is deployed as declared.
/// 4. The first that does not hold refuses the whole registration,
///    and nothing is written.
/// 5. No exposure of a declared tool's is at the place of another
///    exposure of the daemon's: [`conflicts`](crate::exposures::conflicts),
///    which refuses the whole registration too.
async fn record(
    daemon: &Daemon,
    agent: AgentId,
    creator: &Creator,
    declared: &[(String, Template, info::Tool)],
) -> Result<(Vec<Tool>, Vec<ToolKey>, Vec<ToolKey>), String> {
    let mut tx = daemon.store.begin().await.map_err(|error| error.to_string())?;
    // Every template's lock first, in the one order whoever takes
    // them: what makes a tool of a template and what removes one are
    // serialized on it, and two registrations declaring the same
    // templates in different orders never wait on each other. The
    // templates the agent declared before are locked with them, since
    // a tool of one it declares no more may be removed below.
    let before = tools::of_agent(&mut tx, agent).await.map_err(|error| error.to_string())?;
    let mut locked: Vec<String> = declared.iter().map(|(template_id, _, _)| template_id.clone()).collect();
    locked.extend(before.iter().map(|tool| tool.template.clone()));
    tools::lock_all(&mut tx, &locked).await.map_err(|error| error.to_string())?;
    let mut held = Vec::with_capacity(declared.len());
    for (template_id, template, _) in declared {
        let refused = |why: &str| format!("the dependency {}: {why}", short(template_id));
        match inner::providers(&mut tx, template.provider.as_ref(), &template.fuse_file_mounts, &template.fuse_directory_mounts)
            .await
            .map_err(|error| error.to_string())?
        {
            Checked::Ok(()) => {}
            Checked::Error(why) => return Err(refused(&why)),
        }
        match inner::mounts(&mut tx, None, daemon, template.provider.as_ref(), &template.fuse_file_mounts, &template.fuse_directory_mounts)
            .await
            .map_err(|error| error.to_string())?
        {
            Checks::Ok => {}
            Checks::Forbidden => return Err(refused("a volume it names may not be mounted")),
            Checks::Error(why) | Checks::Unsupported(why) => return Err(refused(&why)),
        }
        // What it exposes is a list of exposures as any is held to.
        if let Some(why) = crate::exposures::check(&mut tx, &template.expose).await.map_err(|error| error.to_string())? {
            return Err(refused(&why));
        }
    }
    // A template the daemon has none of is made by the declaration,
    // the agent its maker; one it has is left as it is, and one that
    // was deleted is there again.
    for (template_id, template, _) in declared {
        tools_templates::create(
            &mut tx,
            &tools_templates::New {
                id: template_id.clone(),
                template: template.clone(),
                creator: creator.clone(),
            },
        )
        .await
        .map_err(|error| error.to_string())?;
    }
    for (template_id, _, document) in declared {
        // How far the tool is shared is its image's to say.
        let scope = document.scope;
        let tool = tools::find_or_create(
            &mut tx,
            &tools::Had {
                template: template_id,
                scope,
                agent,
                creator,
            },
        )
        .await
        .map_err(|error| error.to_string())?;
        tools::holds::declare(&mut tx, tool.id, agent)
            .await
            .map_err(|error| error.to_string())?;
        held.push(tool);
    }
    let tools = held;
    let ids: Vec<ToolKey> = tools.iter().map(|tool| tool.id).collect();
    let left = tools::holds::undeclare_except(&mut tx, agent, &ids)
        .await
        .map_err(|error| error.to_string())?;
    // A tool the agent has no more, that nothing else has, is removed.
    let templates: Vec<String> = before.into_iter().filter(|tool| left.contains(&tool.id)).map(|tool| tool.template).collect();
    let removed = reap::reap(daemon, &mut tx, &templates).await.map_err(|error| error.to_string())?;
    // Rule 5: judged with the holds as this registration leaves
    // them, so a tool it left holds no place against one it declared.
    let keys: Vec<ToolKey> = ids.clone();
    if let Some(why) = crate::exposures::conflicts(&mut tx, &keys).await.map_err(|error| error.to_string())? {
        return Err(why);
    }
    tx.commit().await.map_err(|error| error.to_string())?;
    Ok((tools, left, removed))
}

/// The first eight characters of a template id: what an error names
/// a tool by that has no name yet, its server never having said one.
pub fn short(template_id: &str) -> String {
    template_id.chars().take(8).collect()
}

/// The run's error, naming the dependency by its template's id.
fn error(template_id: &str, reason: &str) -> Error {
    Error(serde_json::json!({
        "kind": "dependency",
        "dependency": template_id,
        "error": reason,
    }))
}
