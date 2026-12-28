"""The port the proxy listens for the program on, and its addresses."""

from __future__ import annotations

from typing import Literal

__all__ = ["INSIDE_PORT"]

INSIDE_PORT = 80
"""The port the proxy listens for the program on, inside the container:
its HTTP surface (the civilization, the MCP server) on the loopback, never
published. The proxy binds it; this package dials it; one copy of the
number."""


def url(path: str, scheme: Literal["http", "ws"] = "http") -> str:
    """The proxy's address for one of its paths, on the container's
    loopback, at `INSIDE_PORT`: the one place the address is spelled."""
    return f"{scheme}://127.0.0.1:{INSIDE_PORT}{path}"
