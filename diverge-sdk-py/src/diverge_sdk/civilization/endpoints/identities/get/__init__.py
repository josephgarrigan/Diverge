"""Getting one of the civilization's identities. One request, one answer. A
client names an identity by its issuer and its subject; the civilization
answers with it as a list would report it - its tags, and no token -
that no identity of the civilization's is the one named, unauthorized, or that it
failed, and the scope finishes. The files are read as they are then.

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
