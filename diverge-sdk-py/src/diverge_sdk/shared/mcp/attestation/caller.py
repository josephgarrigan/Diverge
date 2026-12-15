"""Who is calling, on a request."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, is_none
from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.shared.identity import Identity

from .tool import Tool

__all__ = ["Caller", "CALLER", "AgentVariant", "Client", "ToolVariant", "Public"]


class AgentVariant(Model):
    """An agent of this daemon's, calling from its container:
    `{"kind":"agent","image":{...},"template":...,"index":...,"name":...}`.
    The members of an `Agent`, beside the kind."""

    kind: Literal["agent"] = "agent"
    image: Image
    """The image the agent was made from."""
    template: str
    """The agent's template, by id."""
    index: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The agent's number among all agents ever made from that
    template."""
    name: str | None = Field(default=None, exclude_if=is_none)
    """Its name, when it has one."""


class Client(Model):
    """A client of this daemon's, calling over a connect, a frontend
    request or an API request:
    `{"kind":"client","identity":{"issuer":...,"subject":...},"scope":...}`."""

    kind: Literal["client"] = "client"
    identity: Identity
    """The account the connection is: the identity its token
    established, as every `Creator::Client` names the same client."""
    scope: str
    """The scope the call came on: a random version 4 UUID, lowercase
    and hyphenated, which the daemon minted for that one connect,
    frontend or API scope. Every call on one scope carries the same."""


class ToolVariant(Model):
    """A tool container of this daemon's, calling over its own daemon
    connection by a connect, a frontend request or an API request:
    `{"kind":"tool","tool":{"kind":"tool",...},"scope":...}`."""

    kind: Literal["tool"] = "tool"
    tool: Tool
    """The tool calling, as the daemon attests a tool: its image, its
    template and whose it is. A tool another daemon runs never calls
    here, so its owner is never that. See `Tool`."""
    scope: str
    """The scope the call came on, as a client's is: a random version 4
    UUID the daemon minted for that one connect, frontend or API
    scope."""


class Public(Model):
    """The public, calling by an HTTP request to a URL the tool is
    exposed at: `{"kind":"public","scope":...}`."""

    kind: Literal["public"] = "public"
    scope: str
    """The request it came on, as a scope: a random version 4 UUID,
    lowercase and hyphenated, which the daemon minted for that one
    request. Two requests of one member of the public are two callers:
    nothing tells them one."""


Caller = Annotated[AgentVariant | Client | ToolVariant | Public, Field(discriminator="kind")]
"""The caller, as the daemon attests it on the `_meta` of the four
requests a tool receives (`list_tools`, `list_resources`, `call_tool`,
`read_resource`) and on the `diverge.network` header of every frontend
request and every API request (see `header`). Tagged `kind`, four
kinds, one for each kind of requester a daemon has. The rules:

1. **An agent.** An `Agent` of the daemon that runs the tool: `kind`
   `agent`, with its image and its key. It is the same caller whichever
   way the agent comes (an MCP call its container sent, or a connect, a
   frontend request or an API request it put to the daemon over its own
   daemon connection) so a tool knows one agent by one caller. It
   carries no scope.
2. **A client.** An account of that daemon's reaching the tool over a
   connect, a frontend request or an API request: `kind` `client`, the
   identity the daemon established at the handshake and the scope's id,
   and nothing more.
3. **A tool.** A tool container of that daemon's reaching the tool over
   its own daemon connection: `kind` `tool`, the tool as the daemon
   attests one, and the scope's id.
3a. **The public.** Whoever sent an HTTP request to a public URL the
   tool is exposed at: `kind` `public`, and the id of the one request,
   as a scope's is. Nothing else is known of it, and the daemon judged
   no grant for it. It comes by a frontend request or an API request
   only, never by an MCP call.
4. **Nothing a caller says of itself is trusted.** Every member is the
   daemon's own word, set in place of whatever the caller sent.
5. **A scope is one scope's.** A client's and a tool's `scope` is
   minted for the one connect, frontend or API scope the call came on,
   so two scopes of one caller are two callers to a tool, and two MCP
   sessions. An agent has none, and one session with each tool."""

CALLER: TypeAdapter[AgentVariant | Client | ToolVariant | Public] = TypeAdapter(Caller)
