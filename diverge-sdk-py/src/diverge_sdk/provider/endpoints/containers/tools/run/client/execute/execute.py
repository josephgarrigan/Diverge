"""Starting a tool container."""

from __future__ import annotations

import asyncio
from typing import Literal, TypeAlias

from diverge_sdk.provider.client.answerers import Answerers
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.containers.daemon.request.daemon import Daemon as DaemonRequest
from diverge_sdk.shared.containers.postgres.request.postgres import Postgres as PostgresRequest
from diverge_sdk.shared.containers.response.volume_fuse_served import VolumeFuseServed
from diverge_sdk.shared.containers.response.volume_held import VolumeHeld
from diverge_sdk.shared.containers.response.volume_mode import VolumeMode
from diverge_sdk.shared.containers.response.volume_mount_unsupported import VolumeMountUnsupported
from diverge_sdk.shared.containers.response.volume_mounted import VolumeMounted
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
from ...server.response.id import Id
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
    "volume_held",
    "volume_mounted",
    "volume_fuse_served",
    "volume_mount_unsupported",
    "volume_mode",
    "unsupported",
    "proof_failed",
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

    The last eight are the provider saying so itself, and they are the
    only ones that mean the exchange worked, `refusal` carrying the
    refusal where it has a body:

    - `volume_held`: the named volume is under a stat, a read, a write, a
      filetree, an edit or a delete. Nothing was fetched and nothing was
      deployed; wait for that to end, or name another volume, and ask
      again.
    - `volume_mounted`: a running container has the named volume, and the
      provider mounts a volume of its mode once; stop that container, or
      name another volume, and ask again.
    - `volume_fuse_served`: a FUSE serve has the named volume, and the
      provider does not mount a volume of its mode beside one.
    - `volume_mount_unsupported`: the provider does not mount a volume of
      the named volume's mode; edit the volume's mode, or ask another
      provider.
    - `volume_mode`: the named volume is not in the mode the mount means
      it to have; edit the volume or the mount, and ask again.
    - `unsupported`: the provider runs no containers (its `containers`
      capability is `false`); ask another provider.
    - `proof_failed`: the provider took the image from this caller, and
      the caller did not prove it holds it (see
      `shared.containers.oci.prove`). Nothing was run; answer the proof
      from the image's own bytes, or supply it another way, and ask again.
    - `provider`: the provider could not run the container, and said so;
      its error is `error`."""

    kind: ExecuteErrorKind
    """Which."""
    refusal: VolumeHeld | VolumeMounted | VolumeFuseServed | VolumeMountUnsupported | VolumeMode | None
    """The volume refusal, on the five `volume_` kinds."""
    error: shared_error.Error
    """The provider's error, on `provider`."""

    def __init__(
        self,
        kind: ExecuteErrorKind,
        refusal: VolumeHeld | VolumeMounted | VolumeFuseServed | VolumeMountUnsupported | VolumeMode | None = None,
        error: shared_error.Error = None,
    ) -> None:
        super().__init__(_says(kind, refusal))
        self.kind = kind
        self.refusal = refusal
        self.error = error


def _says(
    kind: ExecuteErrorKind,
    refusal: VolumeHeld | VolumeMounted | VolumeFuseServed | VolumeMountUnsupported | VolumeMode | None,
) -> str:
    name = "" if refusal is None else refusal.name
    if kind == "volume_mode" and isinstance(refusal, VolumeMode):
        return f"the volume `{name}` is in mode `{refusal.mode}`, not the mode the mount names"
    return {
        "send": "the request never went out",
        "request": "tools run request did not serialize",
        "closed": "connection ended before the run answered",
        "frame": "tools run answer did not decode",
        "unanswered": "the run finished without an answer",
        "misrouted": "a frame arrived that does not belong on the main stream",
        "response": "tools run answer did not parse",
        "volume_held": f"the volume `{name}` is under a stat, a read, a write, a filetree, an edit or a delete",
        "volume_mounted": f"a running container has the volume `{name}`, and the provider mounts a volume of its mode once",
        "volume_fuse_served": f"a FUSE serve has the volume `{name}`, and the provider does not mount a volume of its mode beside one",
        "volume_mount_unsupported": f"the provider does not mount a volume of the mode the volume `{name}` is in",
        "volume_mode": f"the volume `{name}` is not in the mode the mount names",
        "unsupported": "the provider runs no containers",
        "proof_failed": "the caller did not prove it holds the image",
        "provider": "the provider could not run the container",
    }[kind]


_serving: set[asyncio.Task[None]] = set()
"""The serving loops running, held so that none is collected while it
runs."""


async def execute(
    handle: Handle, request_frame: request.Frame, answerers: Answerers
) -> tuple[Id, ExecuteHandle, ExecuteStream]:
    """Run a tool container, and hold it.

    The request goes out, and at once a task starts that reads every
    channel the provider opens on the scope and answers it through
    `answerers`; then the main stream's first frame decides (the
    container's id, or the provider's error, or a finish with nothing
    before it, which is the provider that could not serve the run at all)
    and the `ExecuteHandle` a caller keeps is made.

    # The serving task starts before the first frame is read

    The provider asks before it answers: the image's manifest and blobs,
    the container's registration (its permissions held) and the FUSE mounts' first reads are all channels it
    opens on the scope before it sends the id. A run that read the id
    first and served the channels after would wait for an id the provider
    is waiting on it to earn, and neither would move. So the serving task
    starts right after the request goes out; a refusal ends it with the
    scope, since the router closes the scope's request stream with the
    scope.

    # What comes back, and what does not

    The id names the container to anything outside (a later request of
    the runner's) and the handle is the scope: for as long as it is held
    the container runs, and every channel a caller may open into the
    container is a method on it. The main stream carries the container's
    activity after the id, which the `ExecuteStream` hands out one word at
    a time until the run ends: the end `ExecuteHandle.ended` reports.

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
    # Served from here on: the provider's asks precede its id, and the
    # registration among them is answered by this end.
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
    if isinstance(frame, response.VolumeHeldVariant):
        raise ExecuteError("volume_held", refusal=frame.volume_held)
    if isinstance(frame, response.VolumeMountedVariant):
        raise ExecuteError("volume_mounted", refusal=frame.volume_mounted)
    if isinstance(frame, response.VolumeFuseServedVariant):
        raise ExecuteError("volume_fuse_served", refusal=frame.volume_fuse_served)
    if isinstance(frame, response.VolumeMountUnsupportedVariant):
        raise ExecuteError("volume_mount_unsupported", refusal=frame.volume_mount_unsupported)
    if isinstance(frame, response.VolumeModeVariant):
        raise ExecuteError("volume_mode", refusal=frame.volume_mode)
    if isinstance(frame, response.ErrorVariant):
        raise ExecuteError("provider", error=frame.error)
    if frame == "unsupported":
        raise ExecuteError("unsupported")
    if frame == "proof_failed":
        raise ExecuteError("proof_failed")
    # No exchange is in flight before the id; either word first is a
    # provider out of order, which is a frame this end cannot place.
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


def _daemon_half(connection_id: int) -> bytes | None:
    return encoded(
        channel_request.encode, channel_request.Daemon(daemon=DaemonRequest(connection_id=connection_id))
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
    daemon_half=_daemon_half,
    postgres_half=_postgres_half,
    write_body=_write_body,
    write_error=_write_error,
)
"""This family's frames, for the shared answers."""
