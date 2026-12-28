"""The frame-level client: the half that mints scopes and channels.

What a caller of the civilization or the provider protocol holds, and what a
provider holds toward every container's proxy. One connection: its
handshake first (the connection's, not this half's: either end may be
the connector), then split in two. `router` is the read loop: frames off
the connection, forwarded WHOLE to whoever registered for them.
`socket_handle.SocketHandle` is the write half and what a caller keeps
hold of; `handle.Handle` is what every endpoint takes, the four sends,
so that nothing above this line knows which it holds. `registration` is
where the two halves meet: in one event loop, a registry both share is
the queue the Rust sends its registrations over. `dial` is the whole of
it for a civilization: the socket, the handshake as its connector, the split,
and the router's run. `traffic` is what a connection has carried, as its
handle counts it: the frames and the bytes each way, and the scopes open
on it; what whoever keeps several connections to one peer chooses among
them by, and knows an unused one by. `scope` and `channel` are what a
handle hands back.

Every queue here is one frame ahead of its reader, which paces the far
end (see `wire.credit`). The obligation on a caller is therefore sharp:
read what you asked for, or close it, which sends its cancel where it
has one (see `wire.cancel`):

3. **No room.** `send_channel_request` sends a payload that is one of
   the scope's cancels without waiting for room, and spends none.
4. **Acted on where it arrives.** That is the server's end. This end,
   having sent a scope's cancel, sends nothing more in the scope: every
   later send in it is the `scope` `SendError`, and one that was waiting
   returns.
5. **Nothing for what is over.** A cancel a reader posted is sent only
   while the scope, and the channel, are the ones it was made for; a
   scope's cancel is sent once.
6. **Sent on letting go.** Every receiver a handle gives back is armed
   from the connection's table of cancels: closed before its finish,
   each sends its own. One with no cancel sends nothing.
7. **One way.** No cancel arrives at a client, so a router files every
   channel request a server sends.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        channel as channel,
        dial as dial,
        handle as handle,
        registration as registration,
        router as router,
        scope as scope,
        socket_handle as socket_handle,
        traffic as traffic,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(
        __name__, ("channel", "dial", "handle", "registration", "router", "scope", "socket_handle", "traffic")
    )
