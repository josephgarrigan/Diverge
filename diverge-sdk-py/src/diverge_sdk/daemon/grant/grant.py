"""One grant, by the kind it is over."""

from __future__ import annotations

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.permission import events as _events_kind, postgres as _postgres_kind

from . import (
    accounts,
    agents,
    agents_templates,
    daemons,
    identities,
    images,
    postgres_compartments,
    providers,
    providers_daemons,
    roles,
    tools,
    tools_templates,
    volumes,
)

__all__ = [
    "Grant",
    "GRANT",
    "Agents",
    "AgentsTemplates",
    "Tools",
    "ToolsTemplates",
    "Providers",
    "ProvidersDaemons",
    "Daemons",
    "Accounts",
    "Roles",
    "Volumes",
    "Postgres",
    "PostgresCompartments",
    "Events",
    "Images",
    "Identities",
]

_agents = agents.Permission
_agents_templates = agents_templates.Permission
_tools = tools.Permission
_tools_templates = tools_templates.Permission
_providers = providers.Permission
_providers_daemons = providers_daemons.Permission
_daemons = daemons.Permission
_accounts = accounts.Permission
_roles = roles.Permission
_volumes = volumes.Permission
_postgres = _postgres_kind.Permission
_postgres_compartments = postgres_compartments.Permission
_events = _events_kind.Permission
_images = images.Permission
_identities = identities.Permission


class Agents(Strict):
    """Over agents: see `agents.Permission`."""

    agents: _agents


class AgentsTemplates(Strict):
    """Over agent templates: see `agents_templates.Permission`."""

    agents_templates: _agents_templates


class Tools(Strict):
    """Over tools: see `tools.Permission`."""

    tools: _tools


class ToolsTemplates(Strict):
    """Over tool templates, and over giving agents the tools made from
    them: see `tools_templates.Permission`."""

    tools_templates: _tools_templates


class Providers(Strict):
    """Over the daemon's providers: see `providers.Permission`."""

    providers: _providers


class ProvidersDaemons(Strict):
    """Through the daemon's providers, over the daemons connected to
    them: see `providers_daemons.Permission`."""

    providers_daemons: _providers_daemons


class Daemons(Strict):
    """Over the remote daemons it reaches: see `daemons.Permission`."""

    daemons: _daemons


class Accounts(Strict):
    """Over accounts: see `accounts.Permission`."""

    accounts: _accounts


class Roles(Strict):
    """Over roles: see `roles.Permission`."""

    roles: _roles


class Volumes(Strict):
    """Over volumes: see `volumes.Permission`."""

    volumes: _volumes


class Postgres(Strict):
    """Over the database: see `postgres.Permission`."""

    postgres: _postgres


class PostgresCompartments(Strict):
    """Over the database's compartments: see
    `postgres_compartments.Permission`."""

    postgres_compartments: _postgres_compartments


class Events(Strict):
    """Over the events: see `events.Permission`."""

    events: _events


class Images(Strict):
    """Over images: see `images.Permission`."""

    images: _images


class Identities(Strict):
    """Over the host's identities: see `identities.Permission`."""

    identities: _identities


Grant = (
    Agents
    | AgentsTemplates
    | Tools
    | ToolsTemplates
    | Providers
    | ProvidersDaemons
    | Daemons
    | Accounts
    | Roles
    | Volumes
    | Postgres
    | PostgresCompartments
    | Events
    | Images
    | Identities
)
"""One grant: a permission over one kind of thing the daemon holds.
Externally tagged by the kind's name (one object with one member,
`{"agents":...}`, `{"providers":...}`) whose value is that kind's
`Permission`, in one of the shapes `grant` states. Snake case on the
wire: the kinds of `shared.permission.Grant`, which this is built of."""

GRANT: TypeAdapter[Grant] = TypeAdapter(Grant)
