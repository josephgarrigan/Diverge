"""What can go wrong between a program and the proxy."""

from __future__ import annotations

from typing import Literal

__all__ = ["Error", "ErrorKind"]

ErrorKind = Literal["mcp_connect", "mcp_service", "civilization_dial", "autonomous", "autonomous_refused"]
"""Which link failed."""

_MESSAGES: dict[ErrorKind, str] = {
    "mcp_connect": "connecting to the proxy's MCP server failed",
    "mcp_service": "an MCP exchange with the proxy failed",
    "civilization_dial": "dialing the proxy's civilization failed",
    "autonomous": "asking the proxy for a run of the program's own failed",
    "autonomous_refused": "the proxy refused a run of the program's own",
}


class Error(Exception):
    """A failure of the client's own link to the proxy.

    What a tool SAID is never here: the proxy turns a tool's refusal into
    a result the program reads. Kinds are named for the feature they
    belong to, so a program handling one knows which connection it was:

    - `mcp_connect`: dialing or initializing the MCP session failed.
    - `mcp_service`: an MCP exchange could not be carried: the session is
      gone, the proxy answered something this end could not read, or it
      answered with a JSON-RPC error, which is `data`.
    - `civilization_dial`: dialing the proxy's `/civilization` failed: the socket, or
      the upgrade.
    - `autonomous`: asking the proxy for a run of the program's own could
      not be carried: see `Client.autonomous`.
    - `autonomous_refused`: the proxy refused a run of the program's own,
      with `status`: `404` in a tool container.

    The underlying failure, where there is one, is the cause."""

    kind: ErrorKind
    """Which."""
    data: object | None
    """What the server said, where it said something: a JSON-RPC error
    object, or why its answer could not be used."""
    status: int | None
    """The status the proxy answered with: `autonomous_refused`'s alone,
    `None` for every other kind."""

    def __init__(self, kind: ErrorKind, data: object | None = None, *, status: int | None = None) -> None:
        said = data if status is None else status
        super().__init__(_MESSAGES[kind] if said is None else f"{_MESSAGES[kind]}: {said}")
        self.kind = kind
        self.data = data
        self.status = status
