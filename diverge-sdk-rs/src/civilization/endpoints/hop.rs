//! The relay a request carries, taken a hop at a time.

use super::civilizations::CivilizationId;
use super::{ClientRequest, agents, tools};
use crate::shared::relay::Relay;

impl ClientRequest<'_> {
    /// The first ID of the request's [`Relay`], taken off it: the rest is
    /// left as its `relay`, or no `relay` where none is left, and what
    /// is then encoded is the request the next civilization is sent. The
    /// request is the one that was decoded, authorized and logged, and is
    /// never read a second time by other rules. `None`, and nothing
    /// changed, for a request with no `relay` or an empty one, which is
    /// served here, and for an invalid one, which is not a request.
    pub fn take_hop(&mut self) -> Option<CivilizationId> {
        let relay = self.relay_mut()?;
        let Relay(ids) = relay.as_mut()?;
        if ids.is_empty() {
            return None;
        }
        let first = ids.remove(0);
        if ids.is_empty() {
            *relay = None;
        }
        Some(first)
    }

    /// The `relay` member of whichever request this is; `None` for an
    /// invalid request, which has no members.
    fn relay_mut(&mut self) -> Option<&mut Option<Relay>> {
        match self {
            ClientRequest::AgentsCreate(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsGet(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsDelete(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsMessage(frame) => Some(&mut frame.relay),
            ClientRequest::RequestsList(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsList(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsRename(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsAttach(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsDetach(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsTag(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsUntag(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsTemplatesCreate(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsTemplatesGet(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsTemplatesList(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsTemplatesDelete(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsTemplatesTag(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsTemplatesUntag(frame) => Some(&mut frame.relay),
            ClientRequest::RequestsRespond(frame) => Some(&mut frame.relay),
            ClientRequest::IdentitiesDelete(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsTemplatesCreate(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsTemplatesGet(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsTemplatesList(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsTemplatesDelete(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsTemplatesTag(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsTemplatesUntag(frame) => Some(&mut frame.relay),
            ClientRequest::ProvidersGet(frame) => Some(&mut frame.relay),
            ClientRequest::ProvidersList(frame) => Some(&mut frame.relay),
            ClientRequest::AccountsCreate(frame) => Some(&mut frame.relay),
            ClientRequest::AccountsGet(frame) => Some(&mut frame.relay),
            ClientRequest::AccountsList(frame) => Some(&mut frame.relay),
            ClientRequest::AccountsDelete(frame) => Some(&mut frame.relay),
            ClientRequest::AccountsEdit(frame) => Some(&mut frame.relay),
            ClientRequest::AccountsTag(frame) => Some(&mut frame.relay),
            ClientRequest::AccountsUntag(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsDownload(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsUpload(agents::upload::client::request::Frame::File { relay, .. } | agents::upload::client::request::Frame::Directory { relay, .. }) => Some(relay),
            ClientRequest::AgentsTransfer(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsFiletree(frame) => Some(&mut frame.relay),
            ClientRequest::PostgresGet(frame) => Some(&mut frame.relay),
            ClientRequest::PostgresList(frame) => Some(&mut frame.relay),
            ClientRequest::CivilizationsGet(frame) => Some(&mut frame.relay),
            ClientRequest::CivilizationsList(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsList(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsGet(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsTag(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsUntag(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsDelete(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsFiletree(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsDownload(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsUpload(tools::upload::client::request::Frame::File { relay, .. } | tools::upload::client::request::Frame::Directory { relay, .. }) => Some(relay),
            ClientRequest::ToolsTransfer(frame) => Some(&mut frame.relay),
            ClientRequest::EventsList(frame) => Some(&mut frame.relay),
            ClientRequest::Info(frame) => Some(&mut frame.relay),
            ClientRequest::LogsList(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsExec(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsExec(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsTerminal(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsTerminal(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsFrontend(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsConnect(frame) => Some(&mut frame.relay),
            ClientRequest::IdentitiesList(frame) => Some(&mut frame.relay),
            ClientRequest::IdentitiesTag(frame) => Some(&mut frame.relay),
            ClientRequest::IdentitiesLogin(frame) => Some(&mut frame.relay),
            ClientRequest::IdentitiesUntag(frame) => Some(&mut frame.relay),
            ClientRequest::CivilizationsAdd(frame) => Some(&mut frame.relay),
            ClientRequest::CivilizationsEdit(frame) => Some(&mut frame.relay),
            ClientRequest::CivilizationsDelete(frame) => Some(&mut frame.relay),
            ClientRequest::CivilizationsTag(frame) => Some(&mut frame.relay),
            ClientRequest::CivilizationsUntag(frame) => Some(&mut frame.relay),
            ClientRequest::AccountsDisconnect(frame) => Some(&mut frame.relay),
            ClientRequest::ProvidersAdd(frame) => Some(&mut frame.relay),
            ClientRequest::ProvidersEdit(frame) => Some(&mut frame.relay),
            ClientRequest::ProvidersDelete(frame) => Some(&mut frame.relay),
            ClientRequest::ProvidersEnable(frame) => Some(&mut frame.relay),
            ClientRequest::ProvidersDisable(frame) => Some(&mut frame.relay),
            ClientRequest::ProvidersTag(frame) => Some(&mut frame.relay),
            ClientRequest::ProvidersUntag(frame) => Some(&mut frame.relay),
            ClientRequest::ImagesRead(frame) => Some(&mut frame.relay),
            ClientRequest::ImagesList(frame) => Some(&mut frame.relay),
            ClientRequest::ImagesPush(frame) => Some(&mut frame.relay),
            ClientRequest::IdentitiesGet(frame) => Some(&mut frame.relay),
            ClientRequest::ImagesGet(frame) => Some(&mut frame.relay),
            ClientRequest::ImagesDelete(frame) => Some(&mut frame.relay),
            ClientRequest::ImagesPublish(frame) => Some(&mut frame.relay),
            ClientRequest::RequestsCreate(frame) => Some(&mut frame.relay),
            ClientRequest::ImagesMerge(frame) => Some(&mut frame.relay),
            ClientRequest::PostgresCompartmentsList(frame) => Some(&mut frame.relay),
            ClientRequest::PostgresCompartmentsGet(frame) => Some(&mut frame.relay),
            ClientRequest::PostgresCompartmentsTag(frame) => Some(&mut frame.relay),
            ClientRequest::PostgresCompartmentsUntag(frame) => Some(&mut frame.relay),
            ClientRequest::PostgresCompartmentsDelete(frame) => Some(&mut frame.relay),
            ClientRequest::PostgresCompartmentsCreate(frame) => Some(&mut frame.relay),
            ClientRequest::PostgresCompartmentsConnect(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsMemoryUsage(frame) => Some(&mut frame.relay),
            ClientRequest::AgentsDiskUsage(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsMemoryUsage(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsDiskUsage(frame) => Some(&mut frame.relay),
            ClientRequest::LogsAccountsDelete(frame) => Some(&mut frame.relay),
            ClientRequest::LogsToolsDelete(frame) => Some(&mut frame.relay),
            ClientRequest::LogsAgentsDelete(frame) => Some(&mut frame.relay),
            ClientRequest::LogsSize(frame) => Some(&mut frame.relay),
            ClientRequest::ToolsApi(frame) => Some(&mut frame.relay),
            ClientRequest::Invalid(_) => None,
        }
    }
}
