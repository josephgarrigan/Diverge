"""Signing an identity in at the civilization. A client names the
identity and the public client to sign in as. The civilization begins the
device authorization grant, RFC 8628 - the one login there is - and
answers what is needed to approve it - the user code, and where it
is approved - then, once it is decided or the code expires, the
outcome. Then the scope finishes.

The rules:

1. **In the civilization's database.** The civilization asks the issuer,
   polls it, and keeps the identity in its database, with a key made
   for it there: no file is written, and one of the same identity on
   the civilization's host is used no more. The client never
   talks to the issuer, and no token reaches the client.
2. **Approved anywhere.** A device login's code is approved in any
   browser that reaches the issuer's verification page - the
   client's, or another device's - or by a request, where the
   issuer takes approvals so.
3. **Replacing.** An approval as the identity named writes it,
   replacing one already there, signed out or not; an approval as
   another identity writes nothing.
4. **One at a time.** Another login of the identity still waiting is
   `Held` at once, and nothing is
   asked of the issuer.
5. **A cancel** - or the client's connection ending - ends the
   login, and nothing is written.
6. **Not presented.** The identity is one the civilization has from then on; which
   subject the civilization presents at an issuer is still its
   configuration's.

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
