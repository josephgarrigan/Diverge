"""Requests: a question one party puts to others, and the one answer it
gets.

A party `create`s a request — content, as a chat message's is:
conversation, not data — and says whom it is made of: accounts, agents
and tools, each by itself or by tag, or all the party may ask. Every one
of them that `listen`s is sent it, and any of them may answer. The
rules of the whole:

1. **One answer.** The first listener whose answer the daemon takes
   has answered the request, and the creator is sent that answer with
   who gave it. Every other listener that was sent the request is told
   it is withdrawn, and an answer from any of them is not delivered.
   Two answers given at once are one taken and one not.
2. **A request lives with its creator's scope.** The creator
   cancelling, or its connection ending, withdraws the request from
   everyone it was sent to. The daemon keeps no request past the scope
   that made it, and none across a restart.
3. **A listener hears what is made of it, whenever it listens.** A
   request made before a listener's scope opened is sent to it when it
   opens, where the request is still unanswered; its withdrawal
   follows where it comes.
4. **Once on each listen.** A party has at most one listen open, and a
   request reaches a party once on it. A party whose listen ends and
   that listens again is sent again every request still pending that
   is made of it. The creator is told of a party once, the first time
   the party is sent the request, and never again for it.
5. **Who may be asked** is the creator's grants': the `request` action
   over accounts, over agents and over tools, each with its own reach. A request is made of
   those it addresses that the grants reach, and is refused only where
   that is nobody. See `grant`. Listening takes no grant: a listener
   hears only what was made of it.

An account, an agent and a tool each listen and each create. A tool
another daemon runs has no connection of its own to this one, and does
neither."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .id import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        create as create,
        listen as listen,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("create", "listen",))
