"""Sending files on the channels the civilization opens, and hearing the
answer."""

from __future__ import annotations

import asyncio
from collections.abc import AsyncIterable, Callable
from typing import TypeAlias, TypeVar

from diverge_sdk import CHUNK_SIZE
from diverge_sdk.shared.containers import upload as channel_response
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.client.scope import Scope
from diverge_sdk.wire.decode import Decode
from diverge_sdk.wire.encode import Encode
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from .error import OneShotError, OneShotErrorKind, OpenError
from .one_shot import open, read

__all__ = ["AskDecoder", "Content", "Source", "UploadError", "UploadErrorKind", "execute"]

Q = TypeVar("Q")
A = TypeVar("A")

Content: TypeAlias = bytes | AsyncIterable[bytes]
"""A file's content, as a caller supplies it: the whole of it at once,
or pieces as they come, each piece sent as it arrives, sliced to
`CHUNK_SIZE` where it is larger. An empty content is a file with no
bytes: no body on the channel, then the finish. An iterable that raises
partway sends the channel's own error."""

Source: TypeAlias = Callable[[str | None], Content | None]
"""Where a file's content comes from: asked once per file the civilization
opens a channel for, with the file's path as the request named it, or
`None` for the one file of a file upload. `None` back is a file the
caller has no content for: the channel is refused with an error, and the
civilization gives up that file and answers the scope with its error."""

AskDecoder: TypeAlias = Callable[[bytes], str | None]
"""How a content ask is read: the path it names, or `None` for the one
file of a file upload, from the channel request's payload. A payload
that will not decode raises, and the file is refused."""

UploadErrorKind: TypeAlias = OneShotErrorKind
"""Why an upload got no answer: the one-answer kinds."""

class UploadError(Exception):
    """An upload that did not produce an answer: the open failing; the
    connection ending first; a frame that could not be read; the civilization
    finishing the scope without answering; a frame routed here by
    mistake; or an answer that is not what the endpoint reads. Never the
    civilization's answer, which `execute` hands back whole: the error a
    content channel ended in comes back as the civilization's `error`."""

    kind: UploadErrorKind
    """Which."""

    def __init__(self, kind: UploadErrorKind) -> None:
        super().__init__(
            {
                "send": "the upload request never went out",
                "request": "the upload request did not serialize",
                "closed": "the connection ended before the upload was answered",
                "frame": "the answer did not decode",
                "unanswered": "the civilization finished the upload without an answer",
                "misrouted": "a frame that cannot open an answer arrived",
                "response": "the upload answer did not parse",
            }[kind]
        )
        self.kind = kind


async def execute(
    handle: Handle,
    request: Q,
    encode: Encode[Q],
    decode_ask: AskDecoder,
    decode: Decode[A],
    source: Source,
) -> A:
    """Send an upload request, answer every content channel the civilization
    opens on its scope from `source`, and read the one answer.

    The content travels on channels the CIVILIZATION opens (only a responder
    can finish a channel), one per file. Each ask names the file, as the
    request named it, or nothing for a file upload; `source` is asked for that
    file's content, which goes out as the channel's responses in pieces of at
    most `CHUNK_SIZE`, and the channel finishes. A file `source` has no
    content for, or content that raises partway, sends the channel's own error
    and finishes it; the civilization gives up that file and answers the scope
    with its error. The first frame on the scope's response receiver is the
    answer, whichever the civilization chose, and this returns it; a
    civilization that answers before asking for anything (an agent it cannot
    find, unauthorized) is read the same way, and no content is sent.

    Content channels are answered in tasks of their own, so files stream
    at once; one still streaming when the answer arrives ends with the
    scope. An upload that ends with no answer (the caller's own failure,
    a frame that will not read, the awaiting task cancelled) is let go
    of, which sends the upload's cancel, and the civilization stops it where
    the cancel arrives."""
    try:
        scope = await open(handle, request, encode)
    except OpenError as error:
        raise UploadError(error.kind) from error
    answered = False
    try:
        result = await _exchange(handle, scope, decode_ask, decode, source)
        answered = True
        return result
    finally:
        # The asks are read no more. The answer in, only the scope's
        # finish is left: it is taken and let go of, and no cancel is
        # sent. With none, the upload is let go of, and cancelled.
        scope.request_receiver.close()
        if answered:
            scope.response_receiver.disarm()
        else:
            scope.response_receiver.close()


_answering: set[asyncio.Task[None]] = set()
"""The content channels being answered, held so that none is collected
while it runs."""


async def _exchange(handle: Handle, scope: Scope, decode_ask: AskDecoder, decode: Decode[A], source: Source) -> A:
    """The asks answered as they come, until the answer. The two receivers
    are read together: each one's pending read is kept, and only the one
    that finished is read again, so no frame is lost to the race; the
    answer is read first where both are ready."""
    loop = asyncio.get_running_loop()
    asks: asyncio.Task[bytes | None] | None = loop.create_task(scope.request_receiver.recv())
    answers = loop.create_task(scope.response_receiver.recv())
    try:
        while True:
            await asyncio.wait([task for task in (asks, answers) if task is not None], return_when=asyncio.FIRST_COMPLETED)
            # The answer first: the scope's finish ends its asks as it lands,
            # so an answer and the end of the asks may be ready at once, and
            # the answer is what was asked for.
            if answers.done():
                data = answers.result()
                if data is None:
                    raise UploadError("closed")
                try:
                    return read(data, decode)
                except OneShotError as error:
                    raise UploadError(error.kind) from error.__cause__
            if asks is None or not asks.done():
                continue
            data = asks.result()
            if data is None:
                # No more asks: the scope ended, or the connection did, and
                # the answer receiver says which.
                asks = None
                continue
            asks = loop.create_task(scope.request_receiver.recv())
            try:
                frame = server_frame.decode(data)
            except FrameError as cause:
                raise UploadError("frame") from cause
            if isinstance(frame, server_frame.ChannelRequest):
                task = loop.create_task(
                    _answer(handle, frame.scope, frame.channel, _content_for(decode_ask, source, frame.payload))
                )
                _answering.add(task)
                task.add_done_callback(_answering.discard)
    finally:
        for pending in (asks, answers):
            if pending is not None and not pending.done():
                pending.cancel()


def _content_for(decode_ask: AskDecoder, source: Source, payload: bytes) -> Content | None:
    """The content for one ask: none where the ask will not decode."""
    try:
        path = decode_ask(payload)
    except Exception:
        return None
    return source(path)


async def _answer(handle: Handle, scope: int, channel: int, content: Content | None) -> None:
    """One content channel answered: the pieces, then the finish; or the
    error, then the finish. A frame the connection would not take ends
    the answer where it is: the connection is gone, and there is nobody
    to tell."""
    if content is None:
        delivered = await _refuse(handle, scope, channel, "no content for the file asked for")
    else:
        delivered = await _send(handle, scope, channel, content)
    if not delivered:
        return
    try:
        await handle.send_channel_response_finish(scope, channel)
    except Exception:
        return


async def _send(handle: Handle, scope: int, channel: int, content: Content) -> bool:
    """Every piece of `content`, each sliced to `CHUNK_SIZE`, as the
    channel's bodies; content that raises partway is the channel's error
    instead. Whether the last frame was taken."""
    try:
        if isinstance(content, bytes):
            return await _pieces(handle, scope, channel, content)
        async for piece in content:
            if not await _pieces(handle, scope, channel, piece):
                return False
    except Exception as error:
        return await _refuse(handle, scope, channel, str(error))
    return True


async def _pieces(handle: Handle, scope: int, channel: int, piece: bytes) -> bool:
    """One piece, sliced to `CHUNK_SIZE`, as bodies."""
    for at in range(0, len(piece), CHUNK_SIZE):
        if not await _deliver(handle, scope, channel, channel_response.encode(channel_response.Body(body=piece[at : at + CHUNK_SIZE]))):
            return False
    return True


async def _refuse(handle: Handle, scope: int, channel: int, message: str) -> bool:
    """The channel's own error (the `shared.containers.upload`
    response, which the civilization's uploads carry): the civilization gives up the
    file. Whether it was taken."""
    return await _deliver(handle, scope, channel, channel_response.encode(channel_response.ErrorVariant(error=message)))


async def _deliver(handle: Handle, scope: int, channel: int, payload: bytes) -> bool:
    """One channel response, and whether the connection took it."""
    try:
        await handle.send_channel_response(scope, channel, payload)
        return True
    except Exception:
        return False
