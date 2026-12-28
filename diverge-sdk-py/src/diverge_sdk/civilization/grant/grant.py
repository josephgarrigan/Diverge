"""One grant, by the kind it is over."""

from __future__ import annotations

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.permission import events as _events_kind, postgres as _postgres_kind

from . import (
    accounts,
    agents,
    agents_templates,
    civilizations,
    identities,
    images,
    postgres_compartments,
    providers,
    roles,
    tools,
    tools_templates,
)

__all__ = [
    "Grant",
    "GRANT",
    "Agents",
    "AgentsTemplates",
    "Tools",
    "ToolsTemplates",
    "Providers",
    "Civilizations",
    "Accounts",
    "Roles",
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
_civilizations = civilizations.Permission
_accounts = accounts.Permission
_roles = roles.Permission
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
    """Over the civilization's providers: see `providers.Permission`."""

    providers: _providers


class Civilizations(Strict):
    """Over the remote civilizations it reaches: see `civilizations.Permission`."""

    civilizations: _civilizations


class Accounts(Strict):
    """Over accounts: see `accounts.Permission`."""

    accounts: _accounts


class Roles(Strict):
    """Over roles: see `roles.Permission`."""

    roles: _roles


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
    | Civilizations
    | Accounts
    | Roles
    | Postgres
    | PostgresCompartments
    | Events
    | Images
    | Identities
)
"""One grant: a permission over one kind of thing the civilization holds.
Externally tagged by the kind's name (one object with one member,
`{"agents":...}`, `{"providers":...}`) whose value is that kind's
`Permission`, in one of the shapes `grant` states. Snake case on the
wire: the kinds of `shared.permission.Grant`, which this is built of."""

GRANT: TypeAdapter[Grant] = TypeAdapter(Grant)
