"""Making a request of others, and waiting for its answer. One
request, a stream of what becomes of it, and the channel the
caller opens to take it back.

The rules:

1. **Whom it is made of** is the request's
   `to`: all the caller may ask, or the
   accounts, agents and tools it names, each by itself or by a tag.
2. **Made of whom it addresses.** A request is made of every account,
   agent and tool that its `to` addresses, and of no other. A name
   that names nothing refuses nothing.
3. **Refused only where it is made of nobody.** At least one account,
   agent or tool there is, as of the create, is one the request is
   made of, or the answer is
   `NoRecipient`: `all` where
   there is nobody, as much as names that name nothing. Whether any of
   them is listing is not asked.
4. **Created.** `Created` is the
   first response, with the id the civilization drew for it. From then
   until it ends, the request is in the `list` of every
   party it is made of, as each lists.
5. **Answered**, where it takes an answer: the request's
   `respondable` is
   `true`. The first answer the civilization takes, by
   `respond`, ends the request:
   `Responded`, the answer
   and who gave it, then the finish. It is removed from every list.
6. **Taken back.** The caller's
   `Cancel`, or its
   connection ending, ends the request - it is removed from every
   list - and the scope finishes with no answer. A request nobody
   answers is waited on for as long as its scope is open: the
   civilization sets no time on it.
7. **One that takes no answer ends only by rule 6.** A request
   whose `respondable` is `false` is created and listed as any
   other. No answer to it is taken, so there is never a
   `Responded`: its stream
   is `Created`, and the finish that follows the caller taking it
   back.

Split by who SENDS, as everywhere else: the request, the channel
and the executor are in `client`; the answers in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("client", "server",))
