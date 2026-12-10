"""The compartments of the database: the three a container reaches,
listed, tagged, made early, connected to and deleted.

A container's driver dials one of three scopes, `instance`,
`template` or `image`, and each is a `Compartment`: one login role and
one database of the same name, owned by the role, on the daemon's
Postgres server, reached by every container the compartment is of and
by no other. A compartment is made by the first connection that names
it: its record, its role and its database together. Until then it is on no record, is not listed,
and cannot be tagged or deleted; a container that never names one of
its three leaves that one unmade. Only the compartment a connection
names is made by it.

# How each goes

1. **An agent's or a tool's `instance`** goes with the agent's or the
   tool's delete.
2. **An agent's or a tool's `template`** goes with the template's
   delete.
3. **A dependency tool's `instance`** goes with its agent's delete.
4. **A dependency tool's `template`** goes by `delete` alone, and only
   while no agent's last registration declared the dependency
   template. The delete removes the template's every tool with it,
   each with its own `instance`, and the template's body, so that a
   registration declaring it anew makes it anew. Where the compartment
   was never made there is nothing to delete, and a tool of the
   template whose scope is `template` is removed as soon as no agent's
   last registration declares the template.
5. **An `image`** goes by `delete` alone: an agent's image's only
   while no agent template there is contains the image; a tool's
   image's only while no tool template there is contains the image and
   no agent's last registration declared a dependency template of the
   image, since one tool's image is used both ways.

Whether a `delete` would be allowed now is each item's `deletable`:
`false` for the compartments of rules 1 to 3, always. A delete of a
compartment a container holds a connection through, or whose
dependency tool runs, is `InUse`.

`list` lists them, narrowed; `get` answers one; `tag` and `untag`
change one's tags; `delete` removes one.

# Reaching one from outside its container

Two requests are for whoever works on the data itself — moving what an
old compartment holds into a new one, say. `create` makes a
compartment before any connection has, so that it can be tagged and
filled first. `connect` is one Postgres connection into a compartment,
the one a container's driver is given, held by the caller: every
statement the compartment's role may run. Each is an action of the
compartments grant of its own name."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .compartment import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        connect as connect,
        create as create,
        delete as delete,
        get as get,
        list as list,
        tag as tag,
        untag as untag,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("connect", "create", "delete", "get", "list", "tag", "untag",))
