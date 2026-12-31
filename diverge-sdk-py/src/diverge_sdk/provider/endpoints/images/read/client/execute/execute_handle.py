"""The read scope, held: the channels a caller opens on it."""

from __future__ import annotations

import asyncio
from dataclasses import dataclass
from typing import Literal, Never, TypeAlias

from pydantic import TypeAdapter

from diverge_sdk.wire.decode import DecodeError, value_of
from diverge_sdk.provider.client.oci_store import Manifest
from diverge_sdk.shared.containers.icon.response import frame as icon
from diverge_sdk.shared.containers.info.document import Document
from diverge_sdk.shared.containers.info.response import frame as info
from diverge_sdk.shared.containers.oci.blob.request.request import Request as BlobRequest
from diverge_sdk.shared.containers.oci.manifest.request.request import Request as ManifestRequest
from diverge_sdk.shared.containers.oci.prove.request import request as prove_request
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.credit import Receiver
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from .....containers.client.answered import info as answered_info
from .....containers.client.open_error import OpenError
from .....containers.client.streams.channel_stream import ChannelStream
from .....containers.client.unary import UnaryError, unary
from .. import channel_request
from . import answered

__all__ = ["BlobStream", "End", "Held", "More", "ExecuteHandle"]

BlobStream: TypeAlias = ChannelStream[bytes, Never]
"""A blob's pieces, as the provider sends them, for as long as the
channel lives; the finish ends it, and zero pieces before the finish is
a digest the scope's image does not reach. Closed before its finish, it
sends that channel's own cancel, and the scope goes on."""

End = Literal["finished", "closed"]
"""How a read scope answered held ended: `finished`, the finish came
(the cancel was answered, or the provider ended the scope for a reason
it does not say); `closed`, the connection ended before the finish."""


@dataclass(frozen=True, slots=True)
class Held:
    """More platforms found: a civilization's held, after its first."""

    held: list[str]


More: TypeAlias = Held | Literal["settled"] | End
"""What a read scope says on its main stream after its first held: more
platforms found (`Held`); `settled`, a civilization looking no further, the
scope staying open to be asked on; or the scope's `End`."""

_HELD = 0
"""The tag a held leads with on a read scope's main stream, a provider's
and a civilization's alike."""
_SETTLED = 4
"""The tag a civilization's settled is, on its read scope's main stream."""

_PLATFORMS: TypeAdapter[list[str]] = TypeAdapter(list[str])


def _payload(frame: channel_request.Frame) -> bytes:
    return channel_request.encode(frame)


class ExecuteHandle:
    """The read scope of one image, answered held, and held until it is
    cancelled.

    Every channel a client may open on a read scope is a method here: the
    three asks, the document, its three icons, `enough` and the cancel.
    Each opens its own channel, so several may be in flight at once. The
    readers are the run's.

    The Rust's handle, dropped before the scope's finish, sends the
    scope's cancel by itself; here that is `close`, which lets go of the
    scope's answer and so sends the cancel where the scope has not
    finished (see `wire.cancel`)."""

    __slots__ = ("_handle", "_scope", "_platforms", "_main", "_lock", "_end")

    def __init__(self, handle: Handle, scope: int, main: Receiver[bytes], platforms: list[str]) -> None:
        self._handle = handle
        self._scope = scope
        self._platforms = platforms
        self._main = main
        self._lock = asyncio.Lock()
        self._end: End | None = None

    @property
    def platforms(self) -> list[str]:
        """The platforms the first held carried: all a provider can
        supply, or the first a civilization found."""
        return self._platforms

    @property
    def scope(self) -> int:
        """The scope's number, as this end minted it."""
        return self._scope

    async def more(self) -> More:
        """What the scope says next on its main stream. The rules:

        1. **A civilization's scope goes on.** After its first held a civilization
           sends a held for each source it finds that adds platforms,
           carrying those and no other, then exactly one settled: each is
           one `More`.
        2. **A provider's does not.** It says nothing more until the
           finish, which is the `End`.
        3. **Read in order, by one reader.** This and `wait` read the one
           stream: a caller reads every `more` to the settled before it
           waits for the end. Anything else that arrives is passed
           over."""
        async with self._lock:
            if self._end is not None:
                return self._end
            while True:
                data = await self._main.recv()
                if data is None:
                    return self._ended("closed")
                try:
                    envelope = server_frame.decode(data)
                except FrameError:
                    return self._ended("closed")
                if isinstance(envelope, server_frame.ResponseFinish):
                    return self._ended("finished")
                if not isinstance(envelope, server_frame.Response) or not envelope.payload:
                    continue
                tag, rest = envelope.payload[0], envelope.payload[1:]
                if tag == _HELD:
                    try:
                        return Held(value_of(_PLATFORMS, rest))
                    except DecodeError:
                        continue
                if tag == _SETTLED:
                    return "settled"

    def _ended(self, end: End) -> End:
        self._end = end
        return end

    async def enough(self) -> None:
        """Ask a civilization's scope to look no further. Nothing but the
        finish answers on the channel this opens."""
        await self._open("enough")

    async def manifest(self, digest: str) -> Manifest | None:
        """The manifest under `digest`, of the scope's image: `None` for
        the empty finish, a digest the image does not reach."""
        try:
            payload = _payload(channel_request.OciManifest(oci_manifest=ManifestRequest(digest=digest)))
        except Exception as cause:
            raise UnaryError[Never]("request") from cause
        try:
            return await unary(self._handle, self._scope, payload, answered.OciManifest)
        except UnaryError as error:  # pyright: ignore[reportUnknownVariableType]
            if error.kind == "unanswered":
                return None
            raise

    async def blob(self, digest: str) -> BlobStream:
        """The blob under `digest`, piece by piece, for as long as the
        channel lives: every piece appends, the finish ends it, and a
        stream that ends with no piece is a digest the image does not
        reach."""
        try:
            payload = _payload(channel_request.OciBlob(oci_blob=BlobRequest(digest=digest)))
        except Exception as cause:
            raise OpenError("request") from cause
        try:
            channel = await self._handle.send_channel_request(self._scope, payload)
        except Exception as cause:
            raise OpenError("send") from cause
        return ChannelStream(channel.response_receiver, answered.OciBlob)

    async def prove(self, request: prove_request.Request) -> bytes | None:
        """The proof over the scope's image, under `request`'s platform
        and nonce: `None` for the empty finish, a platform that breaks the
        rule of `oci.prove`."""
        try:
            payload = _payload(channel_request.OciProve(oci_prove=request))
        except Exception as cause:
            raise UnaryError[Never]("request") from cause
        try:
            return await unary(self._handle, self._scope, payload, answered.OciProve)
        except UnaryError as error:  # pyright: ignore[reportUnknownVariableType]
            if error.kind == "unanswered":
                return None
            raise

    async def info(self) -> Document | None:
        """The scope's image's `/.diverge/DIVERGE.md`, parsed: `None` for
        an image that ships none. The provider reads the file out of the
        image without running it; a file it cannot read, or that is no
        document, or larger than `MAX_BYTES`, is the `refused`
        `UnaryError`, carrying a `shared.error.Error`."""
        result: Document | None = await unary(
            self._handle, self._scope, _payload("info"), answered_info.Info
        )
        return result

    async def info_frame(self) -> info.Frame:
        """The answer on the scope's info channel, whole: the document,
        that the image ships none, an error, or that the file is larger
        than `MAX_BYTES`. What `info` reads, for a caller that carries the
        answer on as it came."""
        return await unary(self._handle, self._scope, _payload("info"), answered.InfoFrame)

    async def icon_svg(self) -> icon.Frame:
        """The scope's image's SVG icon, its `/.diverge/icon.svg`: the
        answer whole (the file's bytes, that the image ships none, an
        error, or that the file is larger than `MAX_BYTES`). The provider
        reads the file out of the image without running it."""
        return await self._icon("icon_svg")

    async def icon_512(self) -> icon.Frame:
        """The scope's image's 512 by 512 PNG icon, its
        `/.diverge/icon-512.png`: as `icon_svg`."""
        return await self._icon("icon_512")

    async def icon_64(self) -> icon.Frame:
        """The scope's image's 64 by 64 PNG icon, its
        `/.diverge/icon-64.png`: as `icon_svg`."""
        return await self._icon("icon_64")

    async def _icon(self, ask: Literal["icon_svg", "icon_512", "icon_64"]) -> icon.Frame:
        """One icon's channel, opened and read."""
        return await unary(self._handle, self._scope, _payload(ask), answered.Icon)

    async def cancel(self) -> None:
        """End the scope. The channel this opens is answered with a bare
        finish; what follows is the scope's own finish, on `wait`."""
        await self._open("cancel")

    async def _open(self, ask: Literal["enough", "cancel"]) -> None:
        try:
            channel = await self._handle.send_channel_request(self._scope, _payload(ask))
        except Exception as cause:
            raise OpenError("send") from cause
        # Answered by a bare finish, read by nobody.
        channel.response_receiver.close()

    async def wait(self) -> End:
        """The scope's end: the finish, after the cancel, the provider
        ending the scope on its own, or the connection going first. The
        held was read by `execute`; anything else that arrives before the
        finish (a civilization's later helds and its settled, where nobody read
        them with `more`) is passed over. Resolves once, and answers the
        same way again after."""
        async with self._lock:
            if self._end is not None:
                return self._end
            while True:
                data = await self._main.recv()
                if data is None:
                    return self._ended("closed")
                try:
                    envelope = server_frame.decode(data)
                except FrameError:
                    return self._ended("closed")
                if isinstance(envelope, server_frame.ResponseFinish):
                    return self._ended("finished")

    def close(self) -> None:
        """Let go of the scope, as the Rust's drop does: where it has not
        finished, its cancel is sent, and the provider finishes it where
        the cancel arrives. Closing twice, or after the finish, is
        nothing."""
        self._main.close()


