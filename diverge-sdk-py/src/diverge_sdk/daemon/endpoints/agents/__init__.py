"""Agents: what the daemon runs on a caller's behalf, and names.

An agent is an agent container the daemon spawns on a provider (one the
daemon chooses, or the one its create pins it to, with that provider's
volumes mounted) from what the `create` names: a template (`templates`),
which is the image, the limits and the arguments, held by its hash, the
daemon's one `daemon.template` shape typed `"agent"`; and what is the
agent's own: the provider it runs on, and the mounts of providers'
volumes. The daemon holds it under a name of the caller's choosing, one
name, one agent, for as long as the agent exists.

`templates` holds what agents are made from; `create` spawns an agent
under a name from one; `delete` removes one by name; `edit` changes
one's name, its mounts and the tools its record lists; `message` sends
one a message, and what one said and what
was said to it is read by `logs`; `get` answers one as a list would;
`list` lists them, narrowed, with their tags; `tag` and `untag` change
one's tags; `filetree` watches one's container whole; `download` sends
the client a file or a directory out of one's container, `upload` puts
files into it, and `transfer` copies out of it into another agent, a
tool or a volume, the bytes never reaching the client; `exec` runs a
command in it and `terminal` opens a shell; `connect` runs MCP exchanges
as one, as its own container would. The MCP servers an agent calls are
`tools`: those its program declares at its registration, and those its
record lists.

`memory_usage` and `disk_usage` ask how much memory, and how much of its
own disk, one's container is using now: see `daemon.usage`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        connect as connect,
        create as create,
        delete as delete,
        disk_usage as disk_usage,
        download as download,
        edit as edit,
        exec as exec,
        filetree as filetree,
        get as get,
        list as list,
        memory_usage as memory_usage,
        message as message,
        tag as tag,
        templates as templates,
        terminal as terminal,
        transfer as transfer,
        untag as untag,
        upload as upload,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('connect', 'create', 'delete', 'disk_usage', 'download', 'edit', 'exec', 'filetree', 'get', 'list', 'memory_usage', 'message', 'tag', 'templates', 'terminal', 'transfer', 'untag', 'upload', ))
