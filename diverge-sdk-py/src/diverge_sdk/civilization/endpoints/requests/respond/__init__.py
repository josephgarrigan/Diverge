"""Answering a request made of the caller. One request, one answer. A
client names a request by its id and gives its answer; the civilization
answers that the answer was taken, that no request pending made of
the caller has the id, that the request takes no answer, unauthorized,
or that it failed, and the scope finishes. The rules:

1. **Made of the caller.** The request is one pending that is made
   of the caller, judged as a `list` judges it now;
   the caller need not have listed it.
2. **The first answer is the request's.** The answer the civilization
   takes first ends the request: its creator is sent it, with who
   gave it, and every list it was in has it removed. Every later
   answer, given on any connection, is
   `not_found`.
3. **One that takes no answer.** A request whose `respondable` is
   `false` takes none, and stands as it did:
   `NotRespondable`.
4. **Only the caller's own.** Any account, agent or tool answers what
   is made of it, and nothing else, where its authorizer authorizes
   the answer.

Split by who SENDS, as everywhere else. A client asks - so the
question is in `client` - and the civilization answers, so the answer is
in `server`. Neither side holds both halves of the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
