"""Ending one caller's MCP session.

A `request.Request` opens the channel and carries nothing but the
session it names, and a `response.Frame` answers it, once. The rules:

1. The session closed is the one the request's caller names, by its
   `session.key`; the caller is the whole of the request, as
   `session.Sessioned` carries it.
2. Closing a session ends it: its client to the server cancelled, and
   nothing dialled on it again. The caller's next exchange, if one
   comes, makes a new session, as a first exchange does.
3. Closing a session that is not open is closing it: the answer is
   `"closed"` all the same, since the caller has asked for a state that
   already holds.
4. The caller's side asks it when the session is over on its side (the
   one scope a client's or a tool's session was minted for has ended, or
   the agent a session belongs to is deleted) so a tool container's
   proxy holds no session for a caller that will never use it again.

It is an exchange of its own because nothing else says it: a session
is opened by its first exchange, and the end of the caller is not an
exchange with the server at all.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        request as request,
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('request', 'response', ))
