"""What brought a run's container up."""

from __future__ import annotations

from typing import Literal

__all__ = ["Cause"]

Cause = Literal[
    "message",
    "connect",
    "registration",
    "agent_deployed",
    "agent_active",
    "attachment",
    "restart",
    "create",
    "dependency_tool",
    "download",
    "upload",
    "transfer",
    "filetree",
    "exec",
    "terminal",
    "frontend",
    "api",
]
"""What deployed a run, as its `Deployed` says. Exactly one per deploy:
the one thing that found the container down and started it. Snake case
on the wire.

An agent's run is deployed by a `message`, a `connect`, a
`dependency_tool`, a `create` or a `restart` of an eager agent's, or one
of the six requests into its container: a download, an upload, a
transfer, a file tree, a command, a terminal. A tool's run is deployed
by a `registration`, an `agent_deployed`, an `agent_active`, an
`attachment`, a `restart`, a `connect` or one of the eight requests
into its container: those six, a `frontend` request and an `api`
request.

- `message`: a message for the agent, which starts a loop. An agent's
  alone.
- `connect`: a connect scope's opening, or an exchange run as an agent
  on its connect scope that found a tool it is served down.
- `registration`: an agent's program declared the tool at its
  registration. A dependency tool's alone.
- `agent_deployed`: an agent the tool is served to was deployed.
- `agent_active`: a tool an agent is served had gone down while the
  agent's container stayed up, and was brought back for the agent.
- `attachment`: an agent came to be attached to an eager tool.
- `restart`: an eager agent, or an eager tool that is still held, was
  started again: after its container ended, or at the daemon's start.
- `create`: an eager agent was made, and its container started with it.
  An agent's alone.
- `dependency_tool`: a dependency tool of the agent's that mounts the
  agent's files was deployed while the agent's container was down.
- `download`, `upload`, `transfer`, `filetree`, `exec`, `terminal`: a
  request into the container.
- `frontend`, `api`: a request to the tool program's frontend or API. A
  tool's alone."""
