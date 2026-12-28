"""The civilization's identities: the credentials it is signed in with, each one
subject at one issuer.

`list` lists them, each with its tags; `get` answers one of
them, as the list would; `tag` and `untag`
change an identity's tags; `login` signs one in; `delete` deletes one.
The rules:

1. **Where they are kept.** The civilization keeps identities in its
   database, where `login` signs them in. Where its configuration's
   `filesystem_identities` says so, it uses those its host's files hold
   too, as `diverge identities login` signs them in there. Each says which
   it is, as its `source`.
2. **The database's first.** An identity in both is the database's: it is
   listed once, and its file is not read.
3. **Every one,** whether or not the civilization presents it anywhere,
   whether or not it is signed out.
4. **The missing too.** An identity in neither place that has tags, or
   that a record of a remote civilization names as our account there, is
   listed as `missing`: it is signed in again as any other the
   civilization has, or deleted.
5. **No token.** Nothing of an identity is read but its name, and no
   token is ever answered.
6. **A snapshot.** Each listing, and each get, is one answer and the
   finish: nothing is watched, so nothing is kept open.

Split by who SENDS, as everywhere else. A client asks - so the
question is in each endpoint's `client` - and the civilization answers, so
the answer is in its `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        delete as delete,
        get as get,
        list as list,
        login as login,
        tag as tag,
        untag as untag,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('delete', 'get', 'list', 'login', 'tag', 'untag', ))
