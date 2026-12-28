"""Everything a caller answers a running container with, in one value."""

from __future__ import annotations

from dataclasses import dataclass

from .civilization import Civilization
from .mcp_server import McpServer
from .oci_store import OciStore
from .postgres_dialer import PostgresDialer
from .registrar import Registrar

__all__ = ["Answerers"]


@dataclass(frozen=True, slots=True)
class Answerers:
    """The five things a provider opens channels back into a caller for
    while a container runs, assembled once.

    A run executor takes one of these and answers every server-opened channel
    through it: the image's pieces from `oci`, the container's registration (its
    dependencies deployed, its permissions held) from `registrar`, the
    container's database connections through `postgres`, its civilization
    connection through `civilization`, and its tool calls through `mcp`. Every
    ask is answered on a task of its own (answers may be given in any order, and
    an agent making several calls at once is the ordinary case) and the five are
    shared by as many tasks as there are asks: what the Rust's `Arc`s and its
    `Clone` do, a Python reference does.

    The Rust's five type parameters are the five protocols of this module.
    A caller that serves nothing of a kind implements that protocol as
    the empty answer: `None`, a denial, an empty stream, an error."""

    oci: OciStore
    """Whether the caller holds an image, and under what name, its
    manifests and blobs, and the proof that it holds it (`OciStore`)."""
    registrar: Registrar
    """The container's registration: its dependencies run, its
    permissions held (`Registrar`)."""
    postgres: PostgresDialer
    """The database the container dials (`PostgresDialer`)."""
    civilization: Civilization
    """The frames of the container's civilization connection (`Civilization`)."""
    mcp: McpServer
    """The MCP servers the container calls (`McpServer`)."""
