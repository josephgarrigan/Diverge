"""Detaching tools from an agent.

One request, one answer. A client names an agent of its own and the
tool templates its record is to list no more; the civilization answers
that it lists none of them, that no agent is the one named, that the
agent's own template lists some of them, that the agent is using some
of them, or that it failed, and the scope finishes. The rules:

1. **All, or none.** Every tool named is taken, or every one is left
   as it was: the agent is never without some of them and still with
   others.
2. **While the agent runs, too**: its container may be down, up, or
   in the middle of a loop. It is served the tools no more from one
   instant, and told its tool list changed.
3. **Refused while the agent is in one of them.** Where the agent has
   a tool call or a resource read into any of them unanswered, its
   own program's or one made as it on an
   `agents connect`, the answer is `Active`,
   naming those.
4. **A call that comes meanwhile waits.** One the agent makes into a
   tool being taken is neither refused nor sent until the detach is
   decided. The tools taken, it is refused as a call to no tool of
   the agent's; left, it goes on as any call does.
5. **Not a tool of its template.** One the agent's template lists is
   the agent's for as long as the agent is: where any is named the
   answer is `InTemplate`, naming each, whatever else was named and
   whether or not the agent is in it.
6. **Kept.** One nothing has any more is kept, as it is, until it is
   deleted: attached again, it is the same tool.
7. **Once.** A tool the agent's record does not list is detached
   already, and is no failure.

`attach` gives an agent a tool.

Split by who SENDS, as everywhere else. A client asks - so the
question is in `client` - and the civilization answers, so the answer
is in `server`. Neither side holds both halves of the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
