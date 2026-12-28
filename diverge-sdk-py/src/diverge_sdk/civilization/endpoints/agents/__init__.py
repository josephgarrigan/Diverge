"""Agents: what the civilization runs on a caller's behalf, and names.

An agent is an agent container the civilization spawns on a provider (one the
civilization chooses, at each start) from what the `create` names: a template
(`templates`), which is the image, the limits and the arguments, held by its
hash, the civilization's one `civilization.template` shape typed `"agent"`;  the
civilization holds it under a name of the caller's choosing, one name, one
agent, for as long as the agent exists.

`templates` holds what agents are made from; `create` spawns an agent under a
name from one; `delete` removes one by name; `rename` changes one's name;
`attach` gives one a tool, which its record lists from then on, and `detach`
takes tools off; `message` sends one a message, and what one said and
what was said to it is read by `logs`; `get` answers one as a list would; `list`
lists them, narrowed, with their tags; `tag` and `untag` change one's tags;
`filetree` watches one's container whole; `download` sends the client a file or
a directory out of one's container, `upload` puts files into it, and `transfer`
copies out of it into another agent or a tool, the bytes never reaching the
client; `exec` runs a command in it and `terminal` opens a shell; `connect` runs
MCP exchanges as one, as its own container would. The MCP servers an agent calls
are `tools`: those its program declares at its registration, and those its
record lists.

`memory_usage` and `disk_usage` ask how much memory, and how much of its
own disk, one's container is using now: see `civilization.usage`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        attach as attach,
        connect as connect,
        create as create,
        delete as delete,
        detach as detach,
        disk_usage as disk_usage,
        download as download,
        exec as exec,
        filetree as filetree,
        get as get,
        list as list,
        memory_usage as memory_usage,
        message as message,
        rename as rename,
        tag as tag,
        templates as templates,
        terminal as terminal,
        transfer as transfer,
        untag as untag,
        upload as upload,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('attach', 'connect', 'create', 'delete', 'detach', 'disk_usage', 'download', 'exec', 'filetree', 'get', 'list', 'memory_usage', 'message', 'rename', 'tag', 'templates', 'terminal', 'transfer', 'untag', 'upload', ))
