"""Attaching a tool to an agent.

One request, one answer. A client names an agent of its own and one
tool template; the civilization answers that the agent has the tool,
that no agent is the one named, that no template is, or that it
failed, and the scope finishes. The tool is then one the agent's
record lists, beside whatever its program declares: see
`tools`. The rules:

1. **While the agent runs, too**: its container may be down, up, or
   in the middle of a loop.
2. **Judged by its own grant.** It takes one grant over tool
   templates that holds `attach` and reaches both the template and
   the agent, and none over the agent: see
   `grant.tools_templates.Permission`.
3. **It makes the tool.** The template is checked as a program's
   declaration of it is: its image a tool's. The tool is found or
   made under its owner - the agent, or nobody in particular, as
   the image's `scope` says.
4. **Up before it is seen.** On an agent whose container runs the
   tool is deployed and waited for, then served to the agent, which
   is told its tool list changed; one that cannot be deployed is not
   attached, and the agent never sees it. On an agent whose
   container is down the record alone is written, and the agent's
   next start deploys it.
5. **Once.** A tool the agent's record lists already is attached
   already: the answer is the same, and nothing is done.

`detach` takes tools off again.

Split by who SENDS, as everywhere else: the question is in `client`, the
answer in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
