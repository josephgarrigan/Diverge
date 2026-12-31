"""Asking the civilization what it is: its version. One request, one answer.

The civilization's counterpart of the provider's
`info`, less the capabilities: a
civilization holds out none, so the answer is the version alone.

The rules, in order:

1. The version is the civilization's own, `MAJOR.MINOR.PATCH`, read from
   its manifest when it was built. The civilization, the provider and this
   SDK are versioned together, so it is also the revision of the
   protocol the civilization speaks.
2. Served here, it reads nothing: it is answered
   `Info` once the caller's
   authorizer has authorized it.
3. With `relay`, the civilization serves it on another civilization as every
   relayed request is served; a relay the account may not use is
   `unauthorized`, and one that
   fails is `Error`.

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
