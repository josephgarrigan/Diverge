//! Every request, to its handler.

use diverge_sdk::daemon::endpoints::ClientRequest;
use diverge_sdk::wire::decode::Decode as _;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use std::sync::Arc;

use super::{Turn, accounts, agents, daemons, events, identities, images, info, logs, postgres, providers, relay, requests, roles, tools, usage, volumes};
use crate::daemon::Daemon;
use crate::judge::Who;

/// Read `payload` as the request that opened `scope` and hand it to
/// its handler, which answers and finishes the scope — or, when it
/// carries `relay`, to the [`relay`] conduit, which serves it on the
/// daemon named as the account named and carries the answers, the
/// member taken out of what goes on.
///
/// Before either, the request is put in its requester's command log
/// ([`commands::record`](crate::commands::record)), kept once the
/// daemon decides whether to let it through.
///
/// `turn` is the request's place in the order its connection sent it
/// — see [`Turn`] — and is a message's alone: every request that is
/// not a message to an agent lets it go here, before anything is
/// waited on, one that cannot be read among them; a message relayed
/// on lets it go as it is handed to the conduit, since the daemon it
/// is relayed to admits it; and a message served here hands it to its
/// handler, which admits the message in it.
///
/// One arm per request of the wire, so that a request added to the
/// SDK is a request this cannot compile without. Every one of the
/// requests has a handler. A payload that is no request at all is
/// finished with nothing before it, which is what the wire means by a
/// request that was not served.
pub async fn dispatch(scope: ScopeHandle, payload: &[u8], mut turn: Turn, who: Who, daemon: &Arc<Daemon>) {
    let request = ClientRequest::decode(payload).unwrap_or_else(|never| match never {});
    if !matches!(request, ClientRequest::AgentsMessage(_)) {
        turn.pass();
    }
    crate::commands::record(&scope, &request, payload, &who, daemon).await;
    if let Some((relay, bytes)) = relay::peel(payload) {
        drop(turn);
        return relay::serve(scope, &request, bytes, relay, who, daemon).await;
    }
    match request {
        ClientRequest::AgentsCreate(frame) => agents::create::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsGet(frame) => agents::get::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsDelete(frame) => agents::delete::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsMessage(frame) => agents::message::handle(scope, frame, turn, who, daemon).await,
        ClientRequest::AgentsList(frame) => agents::list::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsEdit(frame) => agents::edit::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsTag(frame) => agents::tag::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsUntag(frame) => agents::untag::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsTemplatesCreate(frame) => agents::templates::create::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsTemplatesGet(frame) => agents::templates::get::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsTemplatesList(frame) => agents::templates::list::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsTemplatesDelete(frame) => agents::templates::delete::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsTemplatesTag(frame) => agents::templates::tag::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsTemplatesUntag(frame) => agents::templates::untag::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsTemplatesCreate(frame) => tools::templates::create::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsTemplatesGet(frame) => tools::templates::get::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsTemplatesList(frame) => tools::templates::list::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsTemplatesDelete(frame) => tools::templates::delete::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsTemplatesTag(frame) => tools::templates::tag::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsTemplatesUntag(frame) => tools::templates::untag::handle(scope, frame, who, daemon).await,
        ClientRequest::ProvidersGet(frame) => providers::get::handle(scope, frame, who, daemon).await,
        ClientRequest::ProvidersList(frame) => providers::list::handle(scope, frame, who, daemon).await,
        ClientRequest::AccountsCreate(frame) => accounts::create::handle(scope, frame, who, daemon).await,
        ClientRequest::AccountsGet(frame) => accounts::get::handle(scope, frame, who, daemon).await,
        ClientRequest::AccountsList(frame) => accounts::list::handle(scope, frame, who, daemon).await,
        ClientRequest::AccountsDelete(frame) => accounts::delete::handle(scope, frame, who, daemon).await,
        ClientRequest::AccountsDisconnect(frame) => accounts::disconnect::handle(scope, frame, who, daemon).await,
        ClientRequest::AccountsEdit(frame) => accounts::edit::handle(scope, frame, who, daemon).await,
        ClientRequest::AccountsTag(frame) => accounts::tag::handle(scope, frame, who, daemon).await,
        ClientRequest::AccountsUntag(frame) => accounts::untag::handle(scope, frame, who, daemon).await,
        ClientRequest::RolesCreate(frame) => roles::create::handle(scope, frame, who, daemon).await,
        ClientRequest::RolesGet(frame) => roles::get::handle(scope, frame, who, daemon).await,
        ClientRequest::RolesList(frame) => roles::list::handle(scope, frame, who, daemon).await,
        ClientRequest::RolesDelete(frame) => roles::delete::handle(scope, frame, who, daemon).await,
        ClientRequest::RolesEdit(frame) => roles::edit::handle(scope, frame, who, daemon).await,
        ClientRequest::RolesTag(frame) => roles::tag::handle(scope, frame, who, daemon).await,
        ClientRequest::RolesUntag(frame) => roles::untag::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsDownload(frame) => agents::download::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsUpload(frame) => agents::upload::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsTransfer(frame) => agents::transfer::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesCreate(frame) => volumes::create::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesGet(frame) => volumes::get::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesList(frame) => volumes::list::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesDelete(frame) => volumes::delete::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesEdit(frame) => volumes::edit::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesStat(frame) => volumes::stat::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesDownload(frame) => volumes::download::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesUpload(frame) => volumes::upload::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesTransfer(frame) => volumes::transfer::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesTag(frame) => volumes::tag::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesUntag(frame) => volumes::untag::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsFiletree(frame) => agents::filetree::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsExec(frame) => agents::exec::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsMemoryUsage(frame) => agents::usage::handle(scope, frame.agent, usage::Which::Memory, who, daemon).await,
        ClientRequest::AgentsDiskUsage(frame) => agents::usage::handle(scope, frame.agent, usage::Which::Disk, who, daemon).await,
        ClientRequest::ToolsMemoryUsage(frame) => tools::usage::handle(scope, frame.tool, usage::Which::Memory, who, daemon).await,
        ClientRequest::ToolsDiskUsage(frame) => tools::usage::handle(scope, frame.tool, usage::Which::Disk, who, daemon).await,
        ClientRequest::AgentsTerminal(frame) => agents::terminal::handle(scope, frame, who, daemon).await,
        ClientRequest::AgentsConnect(frame) => agents::connect::handle(scope, frame, who, daemon).await,
        ClientRequest::ProvidersDaemonsList(frame) => providers::daemons::list::handle(scope, frame, who, daemon).await,
        ClientRequest::ProvidersAdd(frame) => providers::add::handle(scope, frame, who, daemon).await,
        ClientRequest::ProvidersEdit(frame) => providers::edit::handle(scope, frame, who, daemon).await,
        ClientRequest::ProvidersDelete(frame) => providers::delete::handle(scope, frame, who, daemon).await,
        ClientRequest::ProvidersEnable(frame) => providers::enable::handle(scope, frame, who, daemon).await,
        ClientRequest::ProvidersDisable(frame) => providers::disable::handle(scope, frame, who, daemon).await,
        ClientRequest::ProvidersTag(frame) => providers::tag::handle(scope, frame, who, daemon).await,
        ClientRequest::ProvidersUntag(frame) => providers::untag::handle(scope, frame, who, daemon).await,
        ClientRequest::ProvidersDaemonsListen(frame) => providers::daemons::listen::handle(scope, frame, who, daemon).await,
        ClientRequest::ProvidersDaemonsMessage(frame) => providers::daemons::message::handle(scope, frame, who, daemon).await,
        ClientRequest::IdentitiesList(frame) => identities::list::handle(scope, frame, who, daemon).await,
        ClientRequest::IdentitiesTag(frame) => identities::tag::handle(scope, frame, who, daemon).await,
        ClientRequest::IdentitiesUntag(frame) => identities::untag::handle(scope, frame, who, daemon).await,
        ClientRequest::DaemonsAdd(frame) => daemons::add::handle(scope, frame, who, daemon).await,
        ClientRequest::DaemonsEdit(frame) => daemons::edit::handle(scope, frame, who, daemon).await,
        ClientRequest::DaemonsDelete(frame) => daemons::delete::handle(scope, frame, who, daemon).await,
        ClientRequest::DaemonsTag(frame) => daemons::tag::handle(scope, frame, who, daemon).await,
        ClientRequest::DaemonsUntag(frame) => daemons::untag::handle(scope, frame, who, daemon).await,
        ClientRequest::IdentitiesLogin(frame) => identities::login::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesFiletree(frame) => volumes::filetree::handle(scope, frame, who, daemon).await,
        ClientRequest::PostgresGet(frame) => postgres::get::handle(scope, frame, who, daemon).await,
        ClientRequest::PostgresList(frame) => postgres::list::handle(scope, frame, who, daemon).await,
        ClientRequest::PostgresCompartmentsList(frame) => postgres::compartments::list::handle(scope, frame, who, daemon).await,
        ClientRequest::PostgresCompartmentsGet(frame) => postgres::compartments::get::handle(scope, frame, who, daemon).await,
        ClientRequest::PostgresCompartmentsTag(frame) => postgres::compartments::tag::handle(scope, frame, who, daemon).await,
        ClientRequest::PostgresCompartmentsUntag(frame) => postgres::compartments::untag::handle(scope, frame, who, daemon).await,
        ClientRequest::PostgresCompartmentsDelete(frame) => postgres::compartments::delete::handle(scope, frame, who, daemon).await,
        ClientRequest::PostgresCompartmentsCreate(frame) => postgres::compartments::create::handle(scope, frame, who, daemon).await,
        ClientRequest::PostgresCompartmentsConnect(frame) => postgres::compartments::connect::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsConnect(frame) => tools::connect::handle(scope, frame, who, daemon).await,
        ClientRequest::DaemonsGet(frame) => daemons::get::handle(scope, frame, who, daemon).await,
        ClientRequest::DaemonsList(frame) => daemons::list::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsList(frame) => tools::list::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsGet(frame) => tools::get::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsTag(frame) => tools::tag::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsUntag(frame) => tools::untag::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsFiletree(frame) => tools::filetree::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsExec(frame) => tools::exec::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsTerminal(frame) => tools::terminal::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsFrontend(frame) => tools::frontend::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsApi(frame) => tools::api::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsDownload(frame) => tools::download::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsUpload(frame) => tools::upload::handle(scope, frame, who, daemon).await,
        ClientRequest::ToolsTransfer(frame) => tools::transfer::handle(scope, frame, who, daemon).await,
        ClientRequest::EventsList(frame) => events::list::handle(scope, frame, who, daemon).await,
        ClientRequest::ImagesRead(frame) => images::read::handle(scope, frame, who, daemon).await,
        ClientRequest::ImagesBuild(frame) => images::build::handle(scope, frame, who, daemon).await,
        ClientRequest::VolumesFuseServe(frame) => volumes::fuse_serve::handle(scope, frame, who, daemon).await,
        ClientRequest::ImagesList(frame) => images::list::handle(scope, frame, who, daemon).await,
        ClientRequest::ImagesPush(frame) => images::push::handle(scope, frame, who, daemon).await,
        ClientRequest::IdentitiesGet(frame) => identities::get::handle(scope, frame, who, daemon).await,
        ClientRequest::ImagesGet(frame) => images::get::handle(scope, frame, who, daemon).await,
        ClientRequest::ImagesDelete(frame) => images::delete::handle(scope, frame, who, daemon).await,
        ClientRequest::ImagesPublish(frame) => images::publish::handle(scope, frame, who, daemon).await,
        ClientRequest::RequestsListen(frame) => requests::listen::handle(scope, frame, who, daemon).await,
        ClientRequest::RequestsCreate(frame) => requests::create::handle(scope, frame, who, daemon).await,
        ClientRequest::ImagesMerge(frame) => images::merge::handle(scope, frame, who, daemon).await,
        ClientRequest::Info(_) => info::handle(scope).await,
        ClientRequest::Logs(frame) => logs::handle(scope, frame, who, daemon).await,
        ClientRequest::Invalid(_) => scope.send_response_finish().await,
    }
}
