"""Deleting one of the civilization's identities. One request, one answer. A
client names an identity by its issuer and its subject; the civilization
answers that it is gone, its key and its tokens with it - or why it is
not - and the scope finishes. The rules:

1. **The database's alone.** An identity that is only a file on the
   civilization's host is not deleted here: `diverge identities remove`
   removes it, there.
2. **What a file is then.** An identity in both has its file used from
   then on, where the civilization uses files at all.
3. **Never the civilization's own.** The identity it is would leave nobody
   able to connect.
4. **Never one in use.** An identity a record of a remote civilization
   names as our account there is not deleted while the record is there,
   whether or not the civilization has the identity: the record is deleted
   first.
5. **Its tags with it,** at once: a tag is on nothing that is gone. The
   one identity whose tags stay is one that has a file besides, which the
   civilization uses from then on.
6. **A missing one is deleted too:** what is left of it is its tags, and
   they go. The issuer is not told of any delete.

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
