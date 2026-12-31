//! Every request, to its handler.

use chrono::Utc;
use diverge_sdk::civilization::endpoints::ClientRequest;
use diverge_sdk::shared::error::Error;
use diverge_sdk::wire::decode::{Decode as _, over};
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use std::pin::Pin;
use std::sync::Arc;

use super::{accounts, agents, civilizations, events, identities, images, info, logs, postgres, providers, relay, requests, tools, usage};
use crate::authorizers::{self, Decision};
use crate::containers::Arrival;
use crate::civilization::Civilization;
use crate::judge::Who;

/// Read `payload` as the request that opened `scope` and hand it to
/// its handler, which answers and finishes the scope — or, when it
/// carries `relay`, to the [`relay`] conduit, which serves it on the
/// civilization named as the account named and carries the answers, the
/// member taken out of what goes on.
///
/// Before either, the request is put to its caller's authorizer. The
/// rules:
///
/// 1. **Every request is asked about, once**, here, before it is relayed
///    or served: see [`authorize`](crate::authorizers::authorize).
///    A payload that is no request is not, and goes nowhere: it is
///    finished here, whatever `relay` its bytes may hold. What a relay
///    sends on is the request decoded here and asked about, encoded
///    again, and never the bytes read a second time.
/// 2. **Then it is logged**, with what came of asking, in its caller's
///    command log: see [`commands::record`](crate::commands::record).
///    `before` is the moment before it is, for a request that deletes
///    what came before itself.
/// 3. **Not authorized, it is answered in its own words**:
///    `Unauthorized`, `UnauthorizedWithMessage` where the authorizer said
///    more, or `UnauthorizedWithError` where no answer came.
/// 4. **A caller that leaves is waited for no longer.** Its cancel, or
///    its connection gone, ends the wait: the request is logged as one
///    its authorizer gave no answer to, not served, and finished with
///    nothing before it.
/// 5. **What it holds, it holds meanwhile**: `arrival` and `relayed`
///    below, so that later messages of the same party to the same agent,
///    and later messages of the same line, wait with it.
/// 6. **Refused, it lets go of them first**, before its answer is
///    written, so that a caller that reads slowly holds nobody's place.
/// 7. **Over [`MAX_VALUE_SIZE`](diverge_sdk::MAX_VALUE_SIZE), it is none
///    of this**: it is answered its own `Error` before anything is asked,
///    and is not logged.
/// 8. **A request takes the memory its own handler needs**, and not what
///    the largest of them does: each is boxed, so that many small requests
///    at once are small together.
///
/// `arrival` is the request's place in its agent's order — see
/// [`Arrivals`](crate::containers::Arrivals) — and is a message's
/// alone, taken as it was read: a message served here hands it to its
/// handler, which admits the message in it; one relayed on was given
/// none, since the civilization it is relayed to orders it; and nothing
/// else has one.
///
/// `relayed` is the place of a message that carries a relay in the
/// line of the civilization it is relayed to, taken as it was read — see
/// [`Relays`](relay::Relays) — so that its sender's are handed on in the order
/// they were read here, and read there in that order; nothing
/// else has one.
///
/// One arm per request of the wire, so that a request added to the
/// SDK is a request this cannot compile without. Every one of the
/// requests has a handler. A payload that is no request at all is
/// finished with nothing before it, which is what the wire means by a
/// request that was not served.
pub async fn dispatch(scope: ScopeHandle, payload: &[u8], mut arrival: Option<Arrival>, relayed: Option<relay::Place>, who: Who, civilization: &Arc<Civilization>) {
    let mut request = ClientRequest::decode(payload).unwrap_or_else(|never| match never {});
    // Rule 7.
    if over(payload.get(1..).unwrap_or_default()) {
        if let Some(mut arrival) = arrival {
            arrival.leave().await;
        }
        drop(relayed);
        if let Some(answer) = request.error(Error::too_large("civilization", "the request")) {
            scope.send_response(&answer).await;
        }
        return scope.send_response_finish().await;
    }
    // Rule 1.
    if matches!(request, ClientRequest::Invalid(_)) {
        if let Some(mut arrival) = arrival {
            arrival.leave().await;
        }
        drop(relayed);
        return scope.send_response_finish().await;
    }
    let path = request.path();
    // Rule 4.
    let gone = async {
        scope.over().await;
    };
    let asked = Box::pin(authorizers::authorize(path, payload, &who, arrival.as_mut(), gone, civilization)).await;
    // Rule 2.
    let before = Utc::now();
    crate::commands::record(path, payload, &who, &asked, civilization);
    // Rules 3 and 6.
    let refusal = match asked.decision {
        Decision::Authorized => None,
        Decision::Unauthorized(None) => Some(request.unauthorized()),
        Decision::Unauthorized(Some(message)) => Some(request.unauthorized_with_message(message)),
        Decision::Failed(error) => Some(request.unauthorized_with_error(error)),
        // Rule 4: nobody is there to be answered.
        Decision::Left => Some(None),
    };
    if let Some(refusal) = refusal {
        if let Some(mut arrival) = arrival {
            arrival.leave().await;
        }
        drop(relayed);
        if let Some(answer) = refusal {
            scope.send_response(&answer).await;
        }
        return scope.send_response_finish().await;
    }
    if let Some(first) = request.take_hop() {
        return Box::pin(relay::serve(scope, &request, first, relayed, civilization)).await;
    }
    // Rule 8.
    let served: Pin<Box<dyn Future<Output = ()> + Send + '_>> = match request {
        ClientRequest::AgentsCreate(frame) => Box::pin(agents::create::handle(scope, frame, who, civilization)),
        ClientRequest::AgentsGet(frame) => Box::pin(agents::get::handle(scope, frame, civilization)),
        ClientRequest::AgentsDelete(frame) => Box::pin(agents::delete::handle(scope, frame, civilization)),
        ClientRequest::AgentsMessage(frame) => Box::pin(agents::message::handle(scope, frame, arrival, who, civilization)),
        ClientRequest::AgentsList(frame) => Box::pin(agents::list::handle(scope, frame, civilization)),
        ClientRequest::AgentsRename(frame) => Box::pin(agents::rename::handle(scope, frame, civilization)),
        ClientRequest::AgentsAttach(frame) => Box::pin(agents::attach::handle(scope, frame, who, civilization)),
        ClientRequest::AgentsDetach(frame) => Box::pin(agents::detach::handle(scope, frame, civilization)),
        ClientRequest::AgentsTag(frame) => Box::pin(agents::tag::handle(scope, frame, civilization)),
        ClientRequest::AgentsUntag(frame) => Box::pin(agents::untag::handle(scope, frame, civilization)),
        ClientRequest::AgentsTemplatesCreate(frame) => Box::pin(agents::templates::create::handle(scope, frame, who, civilization)),
        ClientRequest::AgentsTemplatesGet(frame) => Box::pin(agents::templates::get::handle(scope, frame, civilization)),
        ClientRequest::AgentsTemplatesList(frame) => Box::pin(agents::templates::list::handle(scope, frame, civilization)),
        ClientRequest::AgentsTemplatesDelete(frame) => Box::pin(agents::templates::delete::handle(scope, frame, civilization)),
        ClientRequest::AgentsTemplatesTag(frame) => Box::pin(agents::templates::tag::handle(scope, frame, civilization)),
        ClientRequest::AgentsTemplatesUntag(frame) => Box::pin(agents::templates::untag::handle(scope, frame, civilization)),
        ClientRequest::ToolsTemplatesCreate(frame) => Box::pin(tools::templates::create::handle(scope, frame, who, civilization)),
        ClientRequest::ToolsTemplatesGet(frame) => Box::pin(tools::templates::get::handle(scope, frame, civilization)),
        ClientRequest::ToolsTemplatesList(frame) => Box::pin(tools::templates::list::handle(scope, frame, civilization)),
        ClientRequest::ToolsTemplatesDelete(frame) => Box::pin(tools::templates::delete::handle(scope, frame, civilization)),
        ClientRequest::ToolsTemplatesTag(frame) => Box::pin(tools::templates::tag::handle(scope, frame, civilization)),
        ClientRequest::ToolsTemplatesUntag(frame) => Box::pin(tools::templates::untag::handle(scope, frame, civilization)),
        ClientRequest::ProvidersGet(frame) => Box::pin(providers::get::handle(scope, frame, civilization)),
        ClientRequest::ProvidersList(frame) => Box::pin(providers::list::handle(scope, frame, civilization)),
        ClientRequest::AccountsCreate(frame) => Box::pin(accounts::create::handle(scope, frame, who, civilization)),
        ClientRequest::AccountsGet(frame) => Box::pin(accounts::get::handle(scope, frame, civilization)),
        ClientRequest::AccountsList(frame) => Box::pin(accounts::list::handle(scope, frame, who, civilization)),
        ClientRequest::AccountsDelete(frame) => Box::pin(accounts::delete::handle(scope, frame, who, civilization)),
        ClientRequest::AccountsDisconnect(frame) => Box::pin(accounts::disconnect::handle(scope, frame, who, civilization)),
        ClientRequest::AccountsEdit(frame) => Box::pin(accounts::edit::handle(scope, frame, who, civilization)),
        ClientRequest::AccountsTag(frame) => Box::pin(accounts::tag::handle(scope, frame, civilization)),
        ClientRequest::AccountsUntag(frame) => Box::pin(accounts::untag::handle(scope, frame, civilization)),
        ClientRequest::AgentsDownload(frame) => Box::pin(agents::download::handle(scope, frame, civilization)),
        ClientRequest::AgentsUpload(frame) => Box::pin(agents::upload::handle(scope, frame, civilization)),
        ClientRequest::AgentsTransfer(frame) => Box::pin(agents::transfer::handle(scope, frame, civilization)),
        ClientRequest::AgentsFiletree(frame) => Box::pin(agents::filetree::handle(scope, frame, civilization)),
        ClientRequest::AgentsExec(frame) => Box::pin(agents::exec::handle(scope, frame, civilization)),
        ClientRequest::AgentsMemoryUsage(frame) => Box::pin(agents::usage::handle(scope, frame.agent, usage::Which::Memory, civilization)),
        ClientRequest::AgentsDiskUsage(frame) => Box::pin(agents::usage::handle(scope, frame.agent, usage::Which::Disk, civilization)),
        ClientRequest::ToolsMemoryUsage(frame) => Box::pin(tools::usage::handle(scope, frame.tool, usage::Which::Memory, civilization)),
        ClientRequest::ToolsDiskUsage(frame) => Box::pin(tools::usage::handle(scope, frame.tool, usage::Which::Disk, civilization)),
        ClientRequest::AgentsTerminal(frame) => Box::pin(agents::terminal::handle(scope, frame, civilization)),
        ClientRequest::AgentsConnect(frame) => Box::pin(agents::connect::handle(scope, frame, civilization)),
        ClientRequest::ProvidersAdd(frame) => Box::pin(providers::add::handle(scope, frame, who, civilization)),
        ClientRequest::ProvidersEdit(frame) => Box::pin(providers::edit::handle(scope, frame, civilization)),
        ClientRequest::ProvidersDelete(frame) => Box::pin(providers::delete::handle(scope, frame, civilization)),
        ClientRequest::ProvidersEnable(frame) => Box::pin(providers::enable::handle(scope, frame, civilization)),
        ClientRequest::ProvidersDisable(frame) => Box::pin(providers::disable::handle(scope, frame, civilization)),
        ClientRequest::ProvidersTag(frame) => Box::pin(providers::tag::handle(scope, frame, civilization)),
        ClientRequest::ProvidersUntag(frame) => Box::pin(providers::untag::handle(scope, frame, civilization)),
        ClientRequest::IdentitiesList(frame) => Box::pin(identities::list::handle(scope, frame, civilization)),
        ClientRequest::IdentitiesTag(frame) => Box::pin(identities::tag::handle(scope, frame, civilization)),
        ClientRequest::IdentitiesUntag(frame) => Box::pin(identities::untag::handle(scope, frame, civilization)),
        ClientRequest::CivilizationsAdd(frame) => Box::pin(civilizations::add::handle(scope, frame, who, civilization)),
        ClientRequest::CivilizationsEdit(frame) => Box::pin(civilizations::edit::handle(scope, frame, civilization)),
        ClientRequest::CivilizationsDelete(frame) => Box::pin(civilizations::delete::handle(scope, frame, civilization)),
        ClientRequest::CivilizationsTag(frame) => Box::pin(civilizations::tag::handle(scope, frame, civilization)),
        ClientRequest::CivilizationsUntag(frame) => Box::pin(civilizations::untag::handle(scope, frame, civilization)),
        ClientRequest::IdentitiesLogin(frame) => Box::pin(identities::login::handle(scope, frame, civilization)),
        ClientRequest::PostgresGet(frame) => Box::pin(postgres::get::handle(scope, frame, civilization)),
        ClientRequest::PostgresList(frame) => Box::pin(postgres::list::handle(scope, frame, civilization)),
        ClientRequest::PostgresCompartmentsList(frame) => Box::pin(postgres::compartments::list::handle(scope, frame, civilization)),
        ClientRequest::PostgresCompartmentsGet(frame) => Box::pin(postgres::compartments::get::handle(scope, frame, civilization)),
        ClientRequest::PostgresCompartmentsTag(frame) => Box::pin(postgres::compartments::tag::handle(scope, frame, civilization)),
        ClientRequest::PostgresCompartmentsUntag(frame) => Box::pin(postgres::compartments::untag::handle(scope, frame, civilization)),
        ClientRequest::PostgresCompartmentsDelete(frame) => Box::pin(postgres::compartments::delete::handle(scope, frame, civilization)),
        ClientRequest::PostgresCompartmentsCreate(frame) => Box::pin(postgres::compartments::create::handle(scope, frame, civilization)),
        ClientRequest::PostgresCompartmentsConnect(frame) => Box::pin(postgres::compartments::connect::handle(scope, frame, who, civilization)),
        ClientRequest::CivilizationsGet(frame) => Box::pin(civilizations::get::handle(scope, frame, civilization)),
        ClientRequest::CivilizationsList(frame) => Box::pin(civilizations::list::handle(scope, frame, civilization)),
        ClientRequest::ToolsList(frame) => Box::pin(tools::list::handle(scope, frame, civilization)),
        ClientRequest::ToolsGet(frame) => Box::pin(tools::get::handle(scope, frame, civilization)),
        ClientRequest::ToolsTag(frame) => Box::pin(tools::tag::handle(scope, frame, civilization)),
        ClientRequest::ToolsUntag(frame) => Box::pin(tools::untag::handle(scope, frame, civilization)),
        ClientRequest::ToolsDelete(frame) => Box::pin(tools::delete::handle(scope, frame, civilization)),
        ClientRequest::ToolsFiletree(frame) => Box::pin(tools::filetree::handle(scope, frame, civilization)),
        ClientRequest::ToolsExec(frame) => Box::pin(tools::exec::handle(scope, frame, civilization)),
        ClientRequest::ToolsTerminal(frame) => Box::pin(tools::terminal::handle(scope, frame, civilization)),
        ClientRequest::ToolsFrontend(frame) => Box::pin(tools::frontend::handle(scope, frame, who, civilization)),
        ClientRequest::ToolsApi(frame) => Box::pin(tools::api::handle(scope, frame, who, civilization)),
        ClientRequest::ToolsDownload(frame) => Box::pin(tools::download::handle(scope, frame, civilization)),
        ClientRequest::ToolsUpload(frame) => Box::pin(tools::upload::handle(scope, frame, civilization)),
        ClientRequest::ToolsTransfer(frame) => Box::pin(tools::transfer::handle(scope, frame, civilization)),
        ClientRequest::EventsList(frame) => Box::pin(events::list::handle(scope, frame, civilization)),
        ClientRequest::ImagesRead(frame) => Box::pin(images::read::handle(scope, frame, civilization)),
        ClientRequest::ImagesList(frame) => Box::pin(images::list::handle(scope, frame, civilization)),
        ClientRequest::ImagesPush(frame) => Box::pin(images::push::handle(scope, frame, civilization)),
        ClientRequest::IdentitiesDelete(frame) => Box::pin(identities::delete::handle(scope, frame, civilization)),
        ClientRequest::IdentitiesGet(frame) => Box::pin(identities::get::handle(scope, frame, civilization)),
        ClientRequest::ImagesGet(frame) => Box::pin(images::get::handle(scope, frame, civilization)),
        ClientRequest::ImagesDelete(frame) => Box::pin(images::delete::handle(scope, frame, civilization)),
        ClientRequest::ImagesPublish(frame) => Box::pin(images::publish::handle(scope, frame, civilization)),
        ClientRequest::RequestsList(frame) => Box::pin(requests::list::handle(scope, frame, who, civilization)),
        ClientRequest::RequestsRespond(frame) => Box::pin(requests::respond::handle(scope, frame, who, civilization)),
        ClientRequest::RequestsCreate(frame) => Box::pin(requests::create::handle(scope, frame, who, civilization)),
        ClientRequest::ImagesMerge(frame) => Box::pin(images::merge::handle(scope, frame, civilization)),
        ClientRequest::Info(_) => Box::pin(info::handle(scope)),
        ClientRequest::LogsList(frame) => Box::pin(logs::list::handle(scope, frame, civilization)),
        ClientRequest::LogsAccountsDelete(frame) => Box::pin(logs::accounts::delete::handle(scope, frame, before, civilization)),
        ClientRequest::LogsToolsDelete(frame) => Box::pin(logs::tools::delete::handle(scope, frame, before, civilization)),
        ClientRequest::LogsAgentsDelete(frame) => Box::pin(logs::agents::delete::handle(scope, frame, before, civilization)),
        ClientRequest::LogsSize(frame) => Box::pin(logs::size::handle(scope, frame, civilization)),
        ClientRequest::Invalid(_) => Box::pin(scope.send_response_finish()),
    };
    served.await
}
