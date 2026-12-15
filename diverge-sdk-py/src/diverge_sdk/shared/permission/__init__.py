"""The grants a container's program - a tool's or an agent's -
declares for itself at its registration, and the actions every
grant of the daemon's is made of.

A GRANT is one permission over one kind of thing the daemon holds
- agents, agent templates, tools, tool templates, providers, the
daemons through providers, daemons, accounts, roles, volumes, the
database, its compartments, the events, images, the host's
identities - and on the
wire it is one object with one member, named for the kind, whose
value is the kind's permission: `{"agents":...}`, `{"volumes":...}`.
The shapes are the daemon's own, stated in
`daemon.grant` - to make, over what
exists, giving agents tools, tagging, the one thing.

# A grant reaches all, exactly these, or by tags

How far a grant over what exists reaches is its `within`, a
`Reach`, and it is one of three and never two:

1. **All**: the string `"any"`, every one of the kind.
2. **Exactly these**: the kind's own list - its `Listed`, an object
   of one member - naming the records one by one, each by what
   names it once and for all: `{"ids":[...]}`, `{"volumes":[...]}`,
   `{"agents":[...]}`. It reaches those and no other, whatever their
   tags.
3. **By tags**: a `Tags` test, those carrying every one of some
   tags and any one of others.

A list and tags are never in one grant: there is no writing it. A
tool that is to reach these records and also everything tagged so
declares two grants, since grants only add and none takes from
another. A tagging grant's `within` is the same three; its `tags`,
which tags it may touch, is `"any"` or a listed set. Four kinds
have one word more, `"attached"`: it reaches the records on the
other side from the container that holds the grant - the tools an
agent has, the agents that have a tool - and nothing on that
container's own side. An agent has a tool where its program
declares the tool's template at its registration, or its record
lists it. Over agents (`agents.Within`) the word is the agents
that have the tool that asks, and nothing where an agent asks.
Over tools (`tools.Within`) it is the tools the agent that asks
has, another daemon's among them, and nothing where a tool asks.
Over the two template kinds it is the templates of those same
records: over agent templates (`agents_templates.Within`) the
template of every agent that has the tool that asks; over tool
templates (`tools_templates.Within`) the template of every tool
of this daemon the agent that asks has. Over agents and over tools
there is the word `"self"`, the one record the container that
holds the grant is of. Over agents alone there is one word
besides, `"never_active"`, the agents that have never run.

Where the daemon's own `within` is the kind's list filter, which
may narrow a reach further - by creator, by template, by what is
running - a grant here is the reach and nothing more.

# A list is the arguments', never the image's

A tool's image is meant to travel - run by one caller and another,
declaring the same everywhere - and a record is one daemon's: an
id, an index, a name there. So an image declares no list of its own
choosing. A program whose ARGUMENTS name records - the agents it
is to message, the daemon it is to relay to, the volume it is to
read - reads them out of the arguments it was registered with and
declares those, so the same image declares one list here and
another there, and is held to whichever it was given. A tag is a
convention a template may assume, and `"any"` and the other words
name nobody, so those an image may declare as constants.

The database and the events, of each of which there is one, are a
bare array of actions each, as they are for the daemon. The grants
over providers, through them and over images list providers and
read the tags of the providers' records.

# The actions are defined once

Each kind's `Make` and `Over` - what
brings one into being, what is done to one that exists - live here,
and the daemon's grants are built of them:
`daemon.grant` re-exports every one, so a
grant of a template and a grant of a role hold the same actions and
differ only in how far they reach. `Tagging` and `Within` are
the daemon's too, defined here for the same reason; `Reach` is
this module's alone.

# Where it is carried

A container's program answers its registration with a list of
`Grant`s - the `permissions` of the
`register` answer - at
every start of its container: an agent's and a tool's alike. The
proxy and the provider relay them and read
nothing; the daemon holds the run to exactly these and judges
everything the container asks of it by them, as
`daemon.grant` states a request is judged.
Every type here derives a JSON Schema, because an image embeds its
declarations in the schema of its own documentation.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .reach import *  # noqa: F403
from .tags import *  # noqa: F403
from .tagging import *  # noqa: F403
from .within import *  # noqa: F403
from .grant import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        accounts as accounts,
        agents as agents,
        agents_templates as agents_templates,
        daemons as daemons,
        events as events,
        identities as identities,
        images as images,
        postgres as postgres,
        postgres_compartments as postgres_compartments,
        providers as providers,
        providers_daemons as providers_daemons,
        roles as roles,
        tools as tools,
        tools_templates as tools_templates,
        volumes as volumes,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('accounts', 'agents', 'agents_templates', 'daemons', 'events', 'identities', 'images', 'postgres', 'postgres_compartments', 'providers', 'providers_daemons', 'roles', 'tools', 'tools_templates', 'volumes', ))
