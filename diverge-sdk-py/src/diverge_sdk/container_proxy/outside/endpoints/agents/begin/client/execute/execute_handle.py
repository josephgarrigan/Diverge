"""The begin scope, held for the connection's life."""

from __future__ import annotations

from typing import Never

from diverge_sdk.provider.endpoints.containers.client import ChannelStream, OpenError, UnaryError, unary
from diverge_sdk.provider.endpoints.containers.client.answered import Civilization, Enqueue, Postgres
from diverge_sdk.shared.containers.civilization.client import frame as civilization_client
from diverge_sdk.shared.containers.civilization.request.civilization import Civilization as CivilizationRequest
from diverge_sdk.shared.containers.enqueue.request.request import ChatRequest, StructuredDecisionsRequest
from diverge_sdk.shared.containers.enqueue.response import frame as enqueue_response
from diverge_sdk.shared.containers.postgres.request.postgres import Postgres as PostgresRequest
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.credit import Receiver

from ..channel_request import frame as channel_request

__all__ = ["ExecuteHandle"]


class ExecuteHandle:
    """The begin scope an agent container's server holds.

    Every channel the server may open on it is a method here (a message
    for the agent, the server's half of a database connection and of a
    civilization connection) and so is answering a channel the proxy opened, by
    the proxy's own channel number. Copies share the scope.

    Letting go of it does nothing: no frame is sent. The scope is the
    connection's life, and the connection ends when the container
    does."""

    __slots__ = ("_handle", "_scope")

    def __init__(self, handle: Handle, scope: int) -> None:
        self._handle = handle
        self._scope = scope

    @property
    def scope(self) -> int:
        """The scope's number, as this end minted it."""
        return self._scope

    async def enqueue(self, request: ChatRequest | StructuredDecisionsRequest) -> enqueue_response.Frame:
        """A batch of messages for the agent, in order (starting a loop when
        none runs, handed to the program's queue when one does) answered
        with its fate, every message's alike, whenever that is known;
        nothing times it out. The order is the batch's: see
        `enqueue.request.Request`.

        The request is whole: its `index` among the scope's enqueues, and
        its item: a batch of chat messages, which the lines above are
        about, or one structured decision, which starts a run of its own
        or joins an open one a decision started, and waits for any other
        run to end."""
        try:
            payload = channel_request.encode(channel_request.Enqueue(enqueue=request))
        except Exception as cause:
            raise UnaryError[Never]("request") from cause
        return await unary(self._handle, self._scope, payload, Enqueue)

    async def civilization(self, connection_id: int) -> ChannelStream[civilization_client.Frame, Never]:
        """The server's half of a civilization connection the proxy announced,
        quoting the id the proxy minted: what comes back is every client
        frame the program sent on it, until the finish, which is the
        program's socket ended. See `shared.containers.civilization`."""
        payload = channel_request.encode(channel_request.Civilization(civilization=CivilizationRequest(connection_id=connection_id)))
        return ChannelStream(await self._open(payload), Civilization)

    async def postgres(self, connection_id: int) -> ChannelStream[bytes, Never]:
        """The server's half of a database connection the proxy announced,
        quoting the id the proxy minted: what comes back is everything the
        container's driver wrote, until the finish."""
        payload = channel_request.encode(channel_request.Postgres(postgres=PostgresRequest(connection_id=connection_id)))
        return ChannelStream(await self._open(payload), Postgres)

    async def respond(self, channel: int, payload: bytes) -> None:
        """One answer on a channel the proxy opened, by its number."""
        await self._handle.send_channel_response(self._scope, channel, payload)

    async def finish(self, channel: int) -> None:
        """The end of the answers on a channel the proxy opened."""
        await self._handle.send_channel_response_finish(self._scope, channel)

    async def _open(self, payload: bytes) -> Receiver[bytes]:
        try:
            channel = await self._handle.send_channel_request(self._scope, payload)
        except Exception as cause:
            raise OpenError("send") from cause
        return channel.response_receiver
