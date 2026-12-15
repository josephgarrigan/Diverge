//! One grant, by the kind it is over.

use serde::{Deserialize, Serialize};

use super::{agents, agents_templates, tools, tools_templates, providers, providers_daemons, daemons, accounts, roles, volumes, postgres, postgres_compartments, events, images, identities};

/// One grant: a permission over one kind of thing the daemon holds.
/// Externally tagged by the kind's name — one object with one member,
/// `{"agents":…}`, `{"providers":…}` — whose value is that
/// kind's [`Permission`](agents::Permission), in one of the shapes
/// [`grant`](crate::daemon::grant) states. Snake case on the wire:
/// `"agents"`, `"agents_templates"`, `"tools"`,
/// `"tools_templates"`,
/// `"providers"`, `"providers_daemons"`, `"daemons"`, `"accounts"`,
/// `"roles"`, `"volumes"`,
/// `"postgres"`, `"postgres_compartments"`, `"events"`, `"images"`,
/// `"identities"` — the kinds of
/// [`shared::permission::Grant`](crate::shared::permission::Grant),
/// which this is built of.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Grant {
    /// Over agents: see [`agents::Permission`].
    Agents(agents::Permission),
    /// Over agent templates: see [`agents_templates::Permission`].
    AgentsTemplates(agents_templates::Permission),
    /// Over tools: see [`tools::Permission`].
    Tools(tools::Permission),
    /// Over tool templates, and over giving agents the tools made from
    /// them: see [`tools_templates::Permission`].
    ToolsTemplates(tools_templates::Permission),
    /// Over the daemon's providers: see [`providers::Permission`].
    Providers(providers::Permission),
    /// Through the daemon's providers, over the daemons connected to
    /// them: see [`providers_daemons::Permission`].
    ProvidersDaemons(providers_daemons::Permission),
    /// Over the remote daemons it reaches: see [`daemons::Permission`].
    Daemons(daemons::Permission),
    /// Over accounts: see [`accounts::Permission`].
    Accounts(accounts::Permission),
    /// Over roles: see [`roles::Permission`].
    Roles(roles::Permission),
    /// Over volumes: see [`volumes::Permission`].
    Volumes(volumes::Permission),
    /// Over the database: see [`postgres::Permission`].
    Postgres(postgres::Permission),
    /// Over the database's compartments: see
    /// [`postgres_compartments::Permission`].
    PostgresCompartments(postgres_compartments::Permission),
    /// Over the events: see [`events::Permission`].
    Events(events::Permission),
    /// Over images: see [`images::Permission`].
    Images(images::Permission),
    /// Over the host's identities: see [`identities::Permission`].
    Identities(identities::Permission),
}
