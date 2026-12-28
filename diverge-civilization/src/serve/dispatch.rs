//! Every request, to its handler.

use diverge_sdk::civilization::endpoints::ClientRequest;
use diverge_sdk::wire::decode::Decode as _;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use std::sync::Arc;

use super::{accounts, agents, civilizations, events, identities, images, info, logs, postgres, providers, relay, requests, roles, tools, usage};
use crate::containers::Arrival;
use crate::civilization::Civilization;
use crate::judge::Who;

/// Read `payload` as the request that opened `scope` and hand it to
/// its handler, which answers and finishes the scope — or, when it
/// carries `relay`, to the [`relay`] conduit, which serves it on the
/// civilization named as the account named and carries the answers, the
/// member taken out of what goes on.
///
/// Before either, the request is put in its requester's command log
/// ([`commands::record`](crate::commands::record)), kept once the
/// civilization decides whether to let it through.
///
/// `arrival` is the request's place in its agent's order — see
/// [`Arrivals`](crate::containers::Arrivals) — and is a message's
/// alone, taken as it was read: a message served here hands it to its
/// handler, which admits the message in it; one relayed on was given
/// none, since the civilization it is relayed to orders it; and nothing
/// else has one.
///
/// `relayed` is the place of a request that carries a relay in the
/// line of the civilization it is relayed to, taken as it was read — see
/// [`Relays`](relay::Relays) — so that it is handed on in the order
/// this connection read it, and read there in that order; nothing
/// else has one.
///
/// One arm per request of the wire, so that a request added to the
/// SDK is a request this cannot compile without. Every one of the
/// requests has a handler. A payload that is no request at all is
/// finished with nothing before it, which is what the wire means by a
/// request that was not served.
pub async fn dispatch(scope: ScopeHandle, payload: &[u8], arrival: Option<Arrival>, relayed: Option<relay::Place>, who: Who, civilization: &Arc<Civilization>) {
    let request = ClientRequest::decode(payload).unwrap_or_else(|never| match never {});
    crate::commands::record(&scope, &request, payload, &who, civilization).await;
    if let Some((relay, bytes)) = relay::peel(payload) {
        return relay::serve(scope, &request, bytes, relay, relayed, who, civilization).await;
    }
    match request {
        ClientRequest::AgentsCreate(frame) => agents::create::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsGet(frame) => agents::get::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsDelete(frame) => agents::delete::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsMessage(frame) => agents::message::handle(scope, frame, arrival, who, civilization).await,
        ClientRequest::AgentsList(frame) => agents::list::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsRename(frame) => agents::rename::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsAttach(frame) => agents::attach::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsDetach(frame) => agents::detach::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsTag(frame) => agents::tag::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsUntag(frame) => agents::untag::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsTemplatesCreate(frame) => agents::templates::create::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsTemplatesGet(frame) => agents::templates::get::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsTemplatesList(frame) => agents::templates::list::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsTemplatesDelete(frame) => agents::templates::delete::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsTemplatesTag(frame) => agents::templates::tag::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsTemplatesUntag(frame) => agents::templates::untag::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsTemplatesCreate(frame) => tools::templates::create::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsTemplatesGet(frame) => tools::templates::get::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsTemplatesList(frame) => tools::templates::list::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsTemplatesDelete(frame) => tools::templates::delete::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsTemplatesTag(frame) => tools::templates::tag::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsTemplatesUntag(frame) => tools::templates::untag::handle(scope, frame, who, civilization).await,
        ClientRequest::ProvidersGet(frame) => providers::get::handle(scope, frame, who, civilization).await,
        ClientRequest::ProvidersList(frame) => providers::list::handle(scope, frame, who, civilization).await,
        ClientRequest::AccountsCreate(frame) => accounts::create::handle(scope, frame, who, civilization).await,
        ClientRequest::AccountsGet(frame) => accounts::get::handle(scope, frame, who, civilization).await,
        ClientRequest::AccountsList(frame) => accounts::list::handle(scope, frame, who, civilization).await,
        ClientRequest::AccountsDelete(frame) => accounts::delete::handle(scope, frame, who, civilization).await,
        ClientRequest::AccountsDisconnect(frame) => accounts::disconnect::handle(scope, frame, who, civilization).await,
        ClientRequest::AccountsEdit(frame) => accounts::edit::handle(scope, frame, who, civilization).await,
        ClientRequest::AccountsTag(frame) => accounts::tag::handle(scope, frame, who, civilization).await,
        ClientRequest::AccountsUntag(frame) => accounts::untag::handle(scope, frame, who, civilization).await,
        ClientRequest::RolesCreate(frame) => roles::create::handle(scope, frame, who, civilization).await,
        ClientRequest::RolesGet(frame) => roles::get::handle(scope, frame, who, civilization).await,
        ClientRequest::RolesList(frame) => roles::list::handle(scope, frame, who, civilization).await,
        ClientRequest::RolesDelete(frame) => roles::delete::handle(scope, frame, who, civilization).await,
        ClientRequest::RolesEdit(frame) => roles::edit::handle(scope, frame, who, civilization).await,
        ClientRequest::RolesTag(frame) => roles::tag::handle(scope, frame, who, civilization).await,
        ClientRequest::RolesUntag(frame) => roles::untag::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsDownload(frame) => agents::download::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsUpload(frame) => agents::upload::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsTransfer(frame) => agents::transfer::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsFiletree(frame) => agents::filetree::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsExec(frame) => agents::exec::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsMemoryUsage(frame) => agents::usage::handle(scope, frame.agent, usage::Which::Memory, who, civilization).await,
        ClientRequest::AgentsDiskUsage(frame) => agents::usage::handle(scope, frame.agent, usage::Which::Disk, who, civilization).await,
        ClientRequest::ToolsMemoryUsage(frame) => tools::usage::handle(scope, frame.tool, usage::Which::Memory, who, civilization).await,
        ClientRequest::ToolsDiskUsage(frame) => tools::usage::handle(scope, frame.tool, usage::Which::Disk, who, civilization).await,
        ClientRequest::AgentsTerminal(frame) => agents::terminal::handle(scope, frame, who, civilization).await,
        ClientRequest::AgentsConnect(frame) => agents::connect::handle(scope, frame, who, civilization).await,
        ClientRequest::ProvidersAdd(frame) => providers::add::handle(scope, frame, who, civilization).await,
        ClientRequest::ProvidersEdit(frame) => providers::edit::handle(scope, frame, who, civilization).await,
        ClientRequest::ProvidersDelete(frame) => providers::delete::handle(scope, frame, who, civilization).await,
        ClientRequest::ProvidersEnable(frame) => providers::enable::handle(scope, frame, who, civilization).await,
        ClientRequest::ProvidersDisable(frame) => providers::disable::handle(scope, frame, who, civilization).await,
        ClientRequest::ProvidersTag(frame) => providers::tag::handle(scope, frame, who, civilization).await,
        ClientRequest::ProvidersUntag(frame) => providers::untag::handle(scope, frame, who, civilization).await,
        ClientRequest::IdentitiesList(frame) => identities::list::handle(scope, frame, who, civilization).await,
        ClientRequest::IdentitiesTag(frame) => identities::tag::handle(scope, frame, who, civilization).await,
        ClientRequest::IdentitiesUntag(frame) => identities::untag::handle(scope, frame, who, civilization).await,
        ClientRequest::CivilizationsAdd(frame) => civilizations::add::handle(scope, frame, who, civilization).await,
        ClientRequest::CivilizationsEdit(frame) => civilizations::edit::handle(scope, frame, who, civilization).await,
        ClientRequest::CivilizationsDelete(frame) => civilizations::delete::handle(scope, frame, who, civilization).await,
        ClientRequest::CivilizationsTag(frame) => civilizations::tag::handle(scope, frame, who, civilization).await,
        ClientRequest::CivilizationsUntag(frame) => civilizations::untag::handle(scope, frame, who, civilization).await,
        ClientRequest::IdentitiesLogin(frame) => identities::login::handle(scope, frame, who, civilization).await,
        ClientRequest::PostgresGet(frame) => postgres::get::handle(scope, frame, who, civilization).await,
        ClientRequest::PostgresList(frame) => postgres::list::handle(scope, frame, who, civilization).await,
        ClientRequest::PostgresCompartmentsList(frame) => postgres::compartments::list::handle(scope, frame, who, civilization).await,
        ClientRequest::PostgresCompartmentsGet(frame) => postgres::compartments::get::handle(scope, frame, who, civilization).await,
        ClientRequest::PostgresCompartmentsTag(frame) => postgres::compartments::tag::handle(scope, frame, who, civilization).await,
        ClientRequest::PostgresCompartmentsUntag(frame) => postgres::compartments::untag::handle(scope, frame, who, civilization).await,
        ClientRequest::PostgresCompartmentsDelete(frame) => postgres::compartments::delete::handle(scope, frame, who, civilization).await,
        ClientRequest::PostgresCompartmentsCreate(frame) => postgres::compartments::create::handle(scope, frame, who, civilization).await,
        ClientRequest::PostgresCompartmentsConnect(frame) => postgres::compartments::connect::handle(scope, frame, who, civilization).await,
        ClientRequest::CivilizationsGet(frame) => civilizations::get::handle(scope, frame, who, civilization).await,
        ClientRequest::CivilizationsList(frame) => civilizations::list::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsList(frame) => tools::list::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsGet(frame) => tools::get::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsTag(frame) => tools::tag::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsUntag(frame) => tools::untag::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsFiletree(frame) => tools::filetree::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsExec(frame) => tools::exec::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsTerminal(frame) => tools::terminal::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsFrontend(frame) => tools::frontend::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsApi(frame) => tools::api::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsDownload(frame) => tools::download::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsUpload(frame) => tools::upload::handle(scope, frame, who, civilization).await,
        ClientRequest::ToolsTransfer(frame) => tools::transfer::handle(scope, frame, who, civilization).await,
        ClientRequest::EventsList(frame) => events::list::handle(scope, frame, who, civilization).await,
        ClientRequest::ImagesRead(frame) => images::read::handle(scope, frame, who, civilization).await,
        ClientRequest::ImagesList(frame) => images::list::handle(scope, frame, who, civilization).await,
        ClientRequest::ImagesPush(frame) => images::push::handle(scope, frame, who, civilization).await,
        ClientRequest::IdentitiesDelete(frame) => identities::delete::handle(scope, frame, who, civilization).await,
        ClientRequest::IdentitiesGet(frame) => identities::get::handle(scope, frame, who, civilization).await,
        ClientRequest::ImagesGet(frame) => images::get::handle(scope, frame, who, civilization).await,
        ClientRequest::ImagesDelete(frame) => images::delete::handle(scope, frame, who, civilization).await,
        ClientRequest::ImagesPublish(frame) => images::publish::handle(scope, frame, who, civilization).await,
        ClientRequest::RequestsList(frame) => requests::list::handle(scope, frame, who, civilization).await,
        ClientRequest::RequestsRespond(frame) => requests::respond::handle(scope, frame, who, civilization).await,
        ClientRequest::RequestsCreate(frame) => requests::create::handle(scope, frame, who, civilization).await,
        ClientRequest::ImagesMerge(frame) => images::merge::handle(scope, frame, who, civilization).await,
        ClientRequest::Info(_) => info::handle(scope).await,
        ClientRequest::Logs(frame) => logs::handle(scope, frame, who, civilization).await,
        ClientRequest::Invalid(_) => scope.send_response_finish().await,
    }
}
