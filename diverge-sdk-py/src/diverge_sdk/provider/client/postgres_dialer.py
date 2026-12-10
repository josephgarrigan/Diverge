"""The database that lives with the caller, dialed for a container."""

from __future__ import annotations

from collections.abc import AsyncIterable, AsyncIterator
from typing import Protocol

from diverge_sdk.container_proxy.inside.postgres import Scope

__all__ = ["PostgresDialer"]


class PostgresDialer(Protocol):
    """How a caller carries a container's database connection to a
    database it holds.

    Something inside the container dialed Postgres; the provider carried
    the connection out as a pair of channels correlated by a connection
    id, the provider's half naming the scope the container's driver
    chose by the port it dialed, and the executor hands the id, the
    scope and both halves here: what the container
    writes arrives on `from_container`, verbatim, one piece per frame,
    and ends when the container's socket does; what the database says
    goes back as the iterable handed back (the Rust's associated
    `Connection` stream), likewise verbatim, and its end is the database
    closing the connection. Nothing is parsed: TLS negotiation and every
    protocol extension cross untouched, and a message larger than one
    frame spans several.

    The scope is the one the container's driver dialled, as the
    provider's channel request says it: the dialer reads it there and
    nowhere else.

    `None` declines the dial: the executor finishes the provider's
    channel with nothing, and the container's socket is shut. pgwire is
    client-first, so the first bytes on `from_container` are the
    container's startup message, already waiting."""

    async def dial(
        self, connection_id: int, scope: Scope, from_container: AsyncIterator[bytes]
    ) -> AsyncIterable[bytes] | None:
        """Dial for one connection to `scope`'s compartment, or decline."""
        ...
