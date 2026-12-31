"""A database connection the container opened, carried to the caller's
database."""

from __future__ import annotations

from diverge_sdk.provider.client.postgres_dialer import PostgresDialer
from diverge_sdk.shared.containers.postgres.request.connect import Connect
from diverge_sdk.shared.containers.postgres.response import frame as postgres_response
from diverge_sdk.wire.client.handle import Handle

from ..encoders import Encoders, encoded
from .conduit import Half, carry
from .send import finish, respond_pieces

__all__ = ["postgres"]


async def postgres(
    handle: Handle, scope: int, channel: int, connect: Connect, dialer: PostgresDialer, encoders: Encoders
) -> None:
    """The pair: the dialer is offered the connection, its id and the
    scope it reaches; declined, the provider's channel is finished
    with nothing. Accepted, this end opens its own half (the family's
    `postgres` channel request, quoting the id alone) whose pieces
    the dialer reads, while everything the database says goes out on the
    provider's channel, in pieces of at most the chunk size, until the
    dialer's stream ends; then the finish, which is the database closing
    the connection. Without its half the dialer never hears the
    container, so a half that cannot be built or opened is a dial
    declined."""
    # As it came, whatever its size: a piece over `CHUNK_SIZE` is the
    # dialer's to refuse, which has the words of the database's own
    # protocol.
    half: Half[bytes] = Half(bytes)
    from_database = await dialer.dial(connect.connection_id, connect.scope, half.heard())
    if from_database is None:
        half.open(None)
        return await finish(handle, scope, channel)
    payload = encoders.postgres_half(connect.connection_id)
    if payload is None:
        half.open(None)
        return await finish(handle, scope, channel)

    async def say(piece: bytes) -> None:
        await respond_pieces(handle, scope, channel, piece, lambda body: encoded(postgres_response.encode, body))

    await carry(handle, scope, channel, half, payload, from_database, say)
