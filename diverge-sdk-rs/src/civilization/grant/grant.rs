//! One grant, by the kind it is over.

use serde::{Deserialize, Serialize};

use super::{agents, agents_templates, tools, tools_templates, providers, civilizations, accounts, roles, postgres, postgres_compartments, events, images, identities};

/// One grant: a permission over one kind of thing the civilization holds.
/// Externally tagged by the kind's name — one object with one member,
/// `{"agents":…}`, `{"providers":…}` — whose value is that
/// kind's [`Permission`](agents::Permission), in one of the shapes
/// [`grant`](crate::civilization::grant) states. Snake case on the wire:
/// `"agents"`, `"agents_templates"`, `"tools"`,
/// `"tools_templates"`,
/// `"providers"`, `"civilizations"`, `"accounts"`,
/// `"roles"`,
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
    /// Over the civilization's providers: see [`providers::Permission`].
    Providers(providers::Permission),
    /// Over the remote civilizations it reaches: see [`civilizations::Permission`].
    Civilizations(civilizations::Permission),
    /// Over accounts: see [`accounts::Permission`].
    Accounts(accounts::Permission),
    /// Over roles: see [`roles::Permission`].
    Roles(roles::Permission),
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
