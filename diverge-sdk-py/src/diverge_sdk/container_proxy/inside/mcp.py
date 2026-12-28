"""MCP: the four exchanges the proxy relays to the caller's servers.

At `/mcp` the proxy is a compliant MCP server whose answers all live with
the caller: what it lists and what it calls are the caller's servers,
relayed. The first of the `Client`'s MCP methods to be called dials the
session; the rest share it. The proxy's rules apply to each exchange: an
ask is relayed once and is not asked again, one the caller could not
serve or whose connection went being answered as failed, and a tool
that failed comes back as a result rather than an error.
"""

from __future__ import annotations

from .inside_port import url

__all__ = ["mcp_url"]

_MCP = "/mcp"
"""The path the proxy serves the program's MCP server on."""


def mcp_url() -> str:
    """The URL of the proxy's MCP server, for an MCP client that is not
    this package's.

    A program whose MCP client is somebody else's (a subprocess it
    launches, say, handed a server list) points it here. The one place the
    address is spelled: built from `INSIDE_PORT` and the path the proxy
    serves, so a program that uses this never names either, and a port
    that moves moves for everyone at once. `Client`'s own session dials
    the same URL."""
    return url(_MCP)
