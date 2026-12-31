"""Creating an agent under a name.

One request, one answer. A client names the
`template` an agent is made from, and the name it wants the agent held
under; the civilization answers that the agent is created, with its
template, its index and its name, that the name is already in use,
or that it failed, and the scope finishes. An
agent holds no account: what it may ask of the civilization is its
template's authorizer's to say. The agent has every tool its template
lists from the create, which finds or makes each: where one may not be
made, nothing is, the agent neither, and the answer is the error,
naming its tool template. Whether a tool can be started is not asked:
one that cannot fails the agent's start. The agent's
life is not this
scope's: it goes on after the finish, reached by its name or by its
template and the index answered, until a
`delete`.

Split by who SENDS, as everywhere else. A client asks - so the
question is in `client` - and the civilization answers, so the answer
is in `server`. Neither side holds both halves of the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
