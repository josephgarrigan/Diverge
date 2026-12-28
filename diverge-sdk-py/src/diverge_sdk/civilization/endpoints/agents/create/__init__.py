"""Creating an agent under a name.

One request, one answer. A client names the template (`templates`) an agent is
made from, and the name it wants the agent held under; the civilization answers
that the agent is created, that the name is already in use, forbidden, or that
it failed, and the scope finishes. An agent holds no account: what it may ask of
the civilization is what its program declares at its registration, and no create
says. The agent's life is not this scope's: it goes on after the finish, reached
by its name, until a `delete`.

Split by who SENDS, as everywhere else: the question is in `client`,
the answer in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
