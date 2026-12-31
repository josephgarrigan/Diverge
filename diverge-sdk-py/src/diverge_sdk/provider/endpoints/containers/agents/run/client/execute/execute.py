"""Starting an agent container."""

from __future__ import annotations

import asyncio
from typing import Literal, TypeAlias

from diverge_sdk.provider.client.answerers import Answerers
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.containers.civilization.request.civilization import Civilization as CivilizationRequest
from diverge_sdk.shared.containers.postgres.request.postgres import Postgres as PostgresRequest
from diverge_sdk.shared.containers.response.id import Id
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from .....client import ask as asks
from .....client.encoders import Encoders, encoded
from .....client.scoped import Scoped
from .....client.serve import serve
from .....client.writes import Writes
from ..channel_request import frame as channel_request
from ..channel_response.write_bytes import frame as write_bytes
from ..request import frame as request
from ...server.channel_request import frame as server_channel_request
from ...server.response import frame as response
from .execute_handle import ExecuteHandle
from .execute_stream import ExecuteStream

__all__ = ["execute", "ExecuteError", "ExecuteErrorKind"]

ExecuteErrorKind: TypeAlias = Literal[
    "send",
    "request",
    "closed",
    "frame",
    "unanswered",
    "misrouted",
    "response",
    "unsupported",
    "proof_failed",
    "too_large",
    "provider",
]
"""Why a run never started."""


class ExecuteError(Exception):
    """A run that never started.

    Seven of these are this end's view of something going wrong: `send`,
    the request never went out; `request`, it would not serialize;
    `closed`, the connection ended before anything came back; `frame`,
    what came back was not a frame; `unanswered`, the scope finished
    without an answer in it, the provider could not serve the run at all;
    `misrouted`, a frame arrived that does not belong on the main stream;
    `response`, the response frame did not parse. The cause is beneath.

    The last four are the provider saying so itself, and they are the
    only ones that mean the exchange worked:

    - `unsupported`: the provider runs no containers (its `containers`
      capability is `false`); ask another provider.
    - `proof_failed`: the provider took the image from this caller, and
      the caller did not prove it holds it (see
      `shared.containers.oci.prove`). Nothing was run; answer the proof
      from the image's own bytes, or supply it another way, and ask again.
    - `too_large`: what the program registered with, or refused with, is
      over `MAX_VALUE_SIZE`; the container is not running.
    - `provider`: the provider could not run the container, and said so;
      its error is `error`."""

    kind: ExecuteErrorKind
    """Which."""
    error: shared_error.Error
    """The provider's error, on `provider`."""

    def __init__(
        self,
        kind: ExecuteErrorKind,
        error: shared_error.Error = None,
    ) -> None:
        super().__init__(_says(kind))
        self.kind = kind
        self.error = error


def _says(kind: ExecuteErrorKind) -> str:
    return {
        "send": "the request never went out",
        "request": "agents run request did not serialize",
        "closed": "connection ended before the run answered",
        "frame": "agents run answer did not decode",
        "unanswered": "the run finished without an answer",
        "misrouted": "a frame arrived that does not belong on the main stream",
        "response": "agents run answer did not parse",
        "unsupported": "the provider runs no containers",
        "proof_failed": "the caller did not prove it holds the image",
        "too_large": "what the program answered is over the limit",
        "provider": "the provider could not run the container",
    }[kind]


_serving: set[asyncio.Task[None]] = set()
"""The serving loops running, held so that none is collected while it
runs."""


async def execute(
    handle: Handle, request_frame: request.Frame, answerers: Answerers
) -> tuple[Id, ExecuteHandle, ExecuteStream]:
    """Run an agent container, and hold it.

    The request goes out, and at once a task starts that reads every
    channel the provider opens on the scope and answers it through
    `answerers`; then the main stream's first frame decides (the
    container's id, or the provider's error, or a finish with nothing
    before it, which is the provider that could not serve the run at all)
    and the `ExecuteHandle` a caller keeps is made.

    # The serving task starts before the first frame is read

    The provider asks before it answers: the image's manifest and blobs
    are channels it opens on the scope before it sends the id. A run that
    read the id first and served the channels after would wait for an id the
    provider is waiting on it to earn, and neither would move. So the serving
    task starts right after the request goes out; a refusal ends it with the
    scope, since the router closes the scope's request stream with the scope.

    # What comes back, and what does not

    The id names the container to anything outside (a later request of
    the runner's) and the handle is the scope: for as long as it is held
    the container runs, and every channel a caller may open into the
    container is a method on it. The main stream carries the agent's
    conversation after the id, which the `ExecuteStream` hands out chunk
    by chunk until the run ends: the end `ExecuteHandle.wait` reports.

    # Forgetting the handle ends nothing

    The scope lives until the provider finishes it, which a `cancel`
    provokes, closing the `ExecuteStream` sends, and a dropped connection
    forces. The serving task goes on answering the provider's asks until
    the scope's request stream ends, which the router closes with the
    scope. The task awaiting this cancelled before the id lets go of the
    scope, which sends the run's cancel."""
    try:
        payload = request.encode(request_frame)
    except Exception as cause:
        raise ExecuteError("request") from cause
    try:
        scope = await handle.send_request(payload)
    except Exception as cause:
        raise ExecuteError("send") from cause
    # Served from here on: the provider's asks precede its id.
    writes = Writes()
    task = asyncio.get_running_loop().create_task(
        serve(
            scope.request_receiver,
            handle,
            scope.scope,
            request_frame.image,
            writes,
            answerers,
            _decode_ask,
            _ENCODERS,
        )
    )
    _serving.add(task)
    task.add_done_callback(_serving.discard)
    receiver = scope.response_receiver
    try:
        data = await receiver.recv()
    except asyncio.CancelledError:
        receiver.close()
        raise
    if data is None:
        raise ExecuteError("closed")
    try:
        envelope = server_frame.decode(data)
    except FrameError as cause:
        receiver.close()
        raise ExecuteError("frame") from cause
    if isinstance(envelope, server_frame.ResponseFinish):
        raise ExecuteError("unanswered")
    if not isinstance(envelope, server_frame.Response):
        receiver.close()
        raise ExecuteError("misrouted")
    try:
        frame = response.decode(envelope.payload)
    except Exception as cause:
        # The provider believes the run started. A caller that cannot read
        # the id cannot name the container either, so the run is cancelled
        # rather than left to the connection's end.
        receiver.close()
        await _cancel(handle, scope.scope)
        raise ExecuteError("response") from cause
    if isinstance(frame, response.IdVariant):
        scoped = Scoped(handle, scope.scope, writes, receiver)
        return frame.id, ExecuteHandle(scoped), ExecuteStream(scoped)
    # A refusal: only the finish follows it, and nothing is cancelled.
    receiver.disarm()
    if isinstance(frame, response.ErrorVariant):
        raise ExecuteError("provider", error=frame.error)
    if frame == "unsupported":
        raise ExecuteError("unsupported")
    if frame == "proof_failed":
        raise ExecuteError("proof_failed")
    if frame == "too_large":
        raise ExecuteError("too_large")
    # The agent speaks only after the id, and no loop runs before it; any
    # of the three first is a provider out of order, which is a frame this
    # end cannot place.
    raise ExecuteError("misrouted")


async def _cancel(handle: Handle, scope: int) -> None:
    """The cancel, sent for a run this end cannot hold."""
    try:
        channel = await handle.send_channel_request(scope, channel_request.encode("cancel"))
    except Exception:
        return
    channel.response_receiver.disarm()


def _decode_ask(payload: bytes) -> asks.Ask | None:
    """This family's server-opened ask, read into the one owned form."""
    try:
        frame = server_channel_request.decode(payload)
    except Exception:
        return None
    return asks.of(frame)


def _civilization_half(connection_id: int) -> bytes | None:
    return encoded(
        channel_request.encode, channel_request.Civilization(civilization=CivilizationRequest(connection_id=connection_id))
    )


def _postgres_half(connection_id: int) -> bytes | None:
    return encoded(
        channel_request.encode, channel_request.Postgres(postgres=PostgresRequest(connection_id=connection_id))
    )


def _write_body(piece: bytes) -> bytes | None:
    return encoded(write_bytes.encode, write_bytes.Body(body=piece))


def _write_error(error: shared_error.Error) -> bytes | None:
    return encoded(write_bytes.encode, write_bytes.ErrorVariant(error=error))


_ENCODERS = Encoders(
    civilization_half=_civilization_half,
    postgres_half=_postgres_half,
    write_body=_write_body,
    write_error=_write_error,
)
"""This family's frames, for the shared answers."""
