"""A requester's command log: every request it put to the daemon.

Four kinds of requester put requests to the daemon: an account, an
administrator the configuration names, and a tool's container and an
agent's container, each over its own daemon connection. The daemon keeps
each request as it decides it (one `Command`) in the requester's own
book: an account's and an administrator's book hold commands alone, read
as `logs` subjects of their own; a tool's commands go into its
`tool_log`, beside the calls it was asked; an agent's go into its
`agent_log`, beside its conversation. The rules:

1. One entry per scope request. The channels opened inside a scope are
   not commands.
2. `request` is the request's body as sent, `relay` and all, with every
   value a credential could be in replaced: the `arguments` of the
   template an `agents/templates/create` or a
   `tools/templates/create` makes.
3. `allowed` is `false` exactly when the daemon answered the request
   with its `forbidden`; a request let through that then failed was
   allowed.
4. The entry is kept when the daemon decides: at the first answer, or,
   for a request whose answer is long in coming, the moment it is let
   through.
5. A request the daemon could not read is not kept."""

from .command import *  # noqa: F403
from .item import *  # noqa: F403
from .item_type import *  # noqa: F403
from .item_wrapper import *  # noqa: F403
