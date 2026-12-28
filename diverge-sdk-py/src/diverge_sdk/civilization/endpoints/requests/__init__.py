"""Requests: a question one party puts to others, and the one answer it
gets.

A party `create`s a request — content, as a chat message's is:
conversation, not data — and says whom it is made of: accounts, agents
and tools, each by itself or by tag, or all the party may ask; and says
whether it takes an answer. Each of them finds it in its `list`, once or
watched, and any of them may answer one that takes an answer, by
`respond`, from any connection. The rules of the whole:

1. **One answer.** The first answer the civilization takes has answered the
   request, and the creator is sent that answer with who gave it. The
   request is removed from every list, and a later answer is not taken.
   Two answers given at once are one taken and one not.
2. **A request lives with its creator's scope.** The creator
   cancelling, or its connection ending, takes the request back: it is
   removed from every list. The civilization keeps no request past the scope
   that made it, and none across a restart.
3. **Who may be asked** is the creator's grants': the `request` action
   over accounts, over agents and over tools, each with its own reach. A
   request is made of those it addresses that the grants, as they were
   at the create, reach, and is refused only where that is nobody. See
   `grant`. Listing and answering take no grant: a party lists and
   answers only what is made of it.
4. **A request takes an answer, or takes none**, as its creator says at
   its create: `respondable`, which every create states. One that takes
   none is listed as any other, each party told that it takes none; no
   answer to it is taken. It stands until its creator takes it back, by
   rule 2, and it ends no other way.

An account, an agent and a tool each list, answer and create."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .id import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        create as create,
        list as list,
        respond as respond,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("create", "list", "respond",))
