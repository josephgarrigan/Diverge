"""The civilization protocol: what a caller asks the Diverge civilization for.

The civilization speaks the same frames, scopes and channels the provider
protocol does, over the same `wire` - its
`frame`,
`connection`,
`encode` and `decode`,
the one error shape in `shared.error`, and
the frame-level cores of each half - and defines its own
`endpoints` on top, as the `provider` defines
its own: agents, the tools they have, the templates both are
made from - an agent's a `template`, a tool's another, of
`endpoints.tools.templates` - what an agent's create names, a
`create`, and what an edit carries, a
`patch` - the providers
it dials and the credentials of
those that dial it, and the one
database it serves into every container, its
own or a remote one. Who may ask for any of it is an
account, or a container of the civilization's own,
and what each may ask is its `authorizer`'s to say. Who made each of those is `creator`, carried
by every list item; how one list item points at another is `key`,
and how a request names one of them, by name or once and for all, is
`reference`. What a download sends, one piece of
one file with its path, is `download`'s chunk, and
where a transfer lands is `transfer`'s destination.
How a program points a reader at one tab of one of these is
`link`: a `diverge://` URI, read against the civilization it was shown
from.
Every endpoint's exchange is performed by its `client.execute`, the
four shapes of which are `client`'s. The provider's endpoints are
not the civilization's, and nothing here names them but what a civilization
spawns an agent from."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

__all__ = ["DEFAULT_PORT", "LOCK_FILE"]

DEFAULT_PORT = 14979 + 1
"""The TCP port a civilization accepts the protocol on unless its own
configuration says otherwise: one above the port a provider listens on,
`container_proxy.outside.OUTSIDE_PORT`, so that a civilization and a provider
on one host do not contend for it. What a client dials by default."""

LOCK_FILE = "civilization.lock"
"""The file under a civilization's root (its configuration directory) that a
running civilization holds locked for its life, with its process id inside:
one civilization per root, a second start refused at once, and the lock let
go by the kernel when the holder dies. Named here, beside the port, so
a client that starts or stops a civilization finds it where the civilization does;
see `file_lock`."""

if TYPE_CHECKING:
    from . import (
        agent_log as agent_log,
        authorizer as authorizer,
        client as client,
        command_log as command_log,
        create as create,
        creator as creator,
        download as download,
        endpoints as endpoints,
        expose as expose,
        key as key,
        lifecycle as lifecycle,
        link as link,
        patch as patch,
        reference as reference,
        template as template,
        tool_log as tool_log,
        transfer as transfer,
        usage as usage,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(
        __name__,
        (
            "agent_log", "authorizer",
            "client",
            "command_log",
            "create",
            "creator",
            "download",
            "endpoints",
            "expose",
                        "key",
            "lifecycle",
            "link",
            "patch",
            "reference",
            "template",
            "tool_log",
            "transfer",
            "usage",
        ),
    )
