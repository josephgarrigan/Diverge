"""Agent templates: what an agent is made from, held by its hash.

The shape and the id are the daemon's one `daemon.template`, typed
`"agent"` here: everything about an agent that is not its name, not the
provider it runs on and not its own mounts. A caller makes one with
`create` and names it afterwards by its id, so the same template made
twice is one template; an agent is created from a template by that id,
with a name, a provider and mounts of its own; `get` answers one by id;
`list` lists them, narrowed, with their tags; `delete` removes one no
agent was made from; `tag` and `untag` change a template's tags, which
are the caller's and not in the template's hash. A template lists no
tools: the tools an agent has are its own record's and its program's:
see `daemon.endpoints.tools`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .agent_type import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        create as create,
        delete as delete,
        get as get,
        list as list,
        tag as tag,
        untag as untag,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('create', 'delete', 'get', 'list', 'tag', 'untag', ))
