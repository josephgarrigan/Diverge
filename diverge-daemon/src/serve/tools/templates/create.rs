//! Creating a tool template.

use diverge_sdk::daemon::endpoints::tools::templates::create::client::request;
use diverge_sdk::daemon::endpoints::tools::templates::create::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::daemon::{Daemon, Kind};
use crate::judge::{self, Standing, Who};
use crate::serve::inner::{self, Checked, Mounted};
use crate::serve::reply;
use crate::store::{self, tools_templates};
use crate::store::hash;

/// Answer the create and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, daemon: &Daemon) {
    let answer = match serve(frame, who, daemon).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` without the `create` grant; else the template's id —
/// the hash of its own compact JSON — with `Created` when the daemon
/// made it, or made it again after a delete, and `Exists` when it was
/// there, the same id either way.
///
/// What the template names of a provider and of mounts is checked
/// before it is made:
///
/// 1. A provider with no volume mount is the error: see
///    [`anchored`](inner::anchored).
/// 2. The provider and every mount's provider are on record, every
///    volume named is one its provider lists now, and is served as
///    the mount asks, as an agent's or a tool's create checks its
///    own. A volume that does not exist is the error.
/// 3. The caller holds `mount` over each volume named, else
///    `Forbidden`.
/// 4. A template that names none of them is asked nothing.
/// 5. What the template exposes is a list of exposures as
///    [`check`](crate::exposures::check) holds one: a path that is
///    one, a provider on record, no two alike.
///
/// From its create until its delete the template holds every volume
/// it names: see [`in_use`](crate::volumes::in_use).
async fn serve(frame: request::Frame, who: Who, daemon: &Daemon) -> Result<Frame, store::Error> {
    let mut tx = daemon.store.begin().await?;
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::tools_templates::create(&standing) {
        return Ok(Frame::Forbidden);
    }
    let named = &frame.template;
    if let Some(why) = inner::anchored(named.provider.as_ref()) {
        return Ok(Frame::Error(reply::failure(&why)));
    }
    match inner::providers(&mut tx, named.provider.as_ref(), &named.fuse_file_mounts, &named.fuse_directory_mounts).await? {
        Checked::Ok(()) => {}
        Checked::Error(error) => return Ok(Frame::Error(reply::failure(&error))),
    }
    match inner::mounts(&mut tx, Some(&standing), daemon, named.provider.as_ref(), &named.fuse_file_mounts, &named.fuse_directory_mounts).await? {
        Mounted::Ok => {}
        Mounted::Forbidden => return Ok(Frame::Forbidden),
        Mounted::Error(error) => return Ok(Frame::Error(reply::failure(&error))),
        Mounted::Unsupported(what) => return Ok(Frame::Error(reply::unsupported(&what))),
    }
    if let Some(why) = crate::exposures::check(&mut tx, &named.expose).await? {
        return Ok(Frame::Error(reply::failure(&why)));
    }
    let id = hash::template_id(&frame.template.hashed()).map_err(store::Error::Json)?;
    let new = tools_templates::New {
        id: id.clone(),
        template: frame.template,
        creator: standing.creator.clone(),
    };
    let made = tools_templates::create(&mut tx, &new).await?;
    tx.commit().await?;
    daemon.live.changed(Kind::ToolsTemplates);
    Ok(match made {
        tools_templates::Created::Created => Frame::Created(id),
        tools_templates::Created::Exists => Frame::Exists(id),
    })
}
