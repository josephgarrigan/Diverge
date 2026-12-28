"""Making a request of others, and waiting for its answer. One request, a
stream of what becomes of it, and the channel the caller opens to take
it back.

The rules:

1. **Whom it is made of** is the request's `to`: all the caller may
   ask, or the accounts, agents and tools it names, each by itself or
   by a tag.
2. **Made of whom the caller may ask.** A request is made of every
   account, agent and tool that its `to` addresses AND the caller's
   `request` grant for its kind reaches, and of no other. One
   addressed and not reached is sent nothing and refuses nothing,
   named by itself or by a tag; so is a name that names nothing.
3. **Refused only where it is made of nobody.** The caller holds
   `request` over accounts, over agents or over tools, or the answer
   is `Forbidden`. At least one
   account, agent or tool there is, as of the create, is one the
   request is made of, or the answer is `NoRecipient`: `all` with
   nothing the grants reach, as much as names that name nothing.
   Whether any of them is listening is not asked: a request made of
   parties that are not listening is created, and waits.
4. **Created.** `Created` is the first response, with the id the
   civilization drew for it.
5. **Delivered, once each.** Every listener the request is made of is
   sent it: those listening now, at once, and each that comes to
   listen after, when it does. Each is one `Delivered`, naming whom,
   and no listener is named twice. A listener is judged as it is sent
   the request, by the caller's grants as they were at the create: one
   it is not made of, or the grants do not reach, is sent nothing.
6. **Answered**, where it takes an answer: the request's `respondable`
   is `True`. The first listener whose answer the civilization takes ends
   the request: `Responded`, the answer and who gave it, then the
   finish. Every other listener it was sent to is told it is
   withdrawn.
7. **Taken back.** The caller's `Cancel`, or its connection ending,
   withdraws the request from every listener it was sent to, and the
   scope finishes with no answer. A request nobody answers is waited
   on for as long as its scope is open: the civilization sets no time on it.
8. **One that takes no answer ends only by rule 7.** A request whose
   `respondable` is `False` is created and delivered as any other, by
   rules 1 to 5. No listener's answer to it is taken, so there is
   never a `Responded`: its stream is `Created`, its `Delivered`s, and
   the finish that follows the caller taking it back.

Split by who SENDS, as everywhere else: the request, the channel and
the executor are in `client`; the answers in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("client", "server",))
