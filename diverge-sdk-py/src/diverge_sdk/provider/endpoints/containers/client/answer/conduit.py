"""A pair of channels carried between the provider and an answerer: the
provider's half, answered with what the answerer says, and this end's own
half, read into what the answerer hears. What the Rust's `postgres` and
`civilization` answers each write out, written once."""

from __future__ import annotations

import asyncio
from collections.abc import AsyncIterable, AsyncIterator, Awaitable, Callable
from typing import Generic, TypeVar

from diverge_sdk.wire.client.channel import Channel
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.frame import server as server_frame

from .send import finish

__all__ = ["Half", "carry"]

In = TypeVar("In")
Out = TypeVar("Out")


class Half(Generic[In]):
    """This end's half of a pair, as the answerer hears it: each channel
    response's payload, decoded, as the answerer takes it (so the
    container is given room for its next piece only once the answerer has
    taken this one: the Rust's one-deep channel) until the half's finish,
    which ends it. A payload that will not decode ends it too, and so does
    a half that never opened. `ended` is set once it ends, however it
    ends: the provider's half ended, its finish or the scope with it."""

    __slots__ = ("_decode", "_opened", "ended")

    def __init__(self, decode: Callable[[bytes], In]) -> None:
        self._decode = decode
        self._opened: asyncio.Future[Channel | None] = asyncio.get_running_loop().create_future()
        self.ended = asyncio.Event()

    def open(self, channel: Channel | None) -> None:
        """The half opened, or `None`: it never will."""
        if not self._opened.done():
            self._opened.set_result(channel)

    async def heard(self) -> AsyncIterator[In]:
        """What the container sends, lazily."""
        channel = await self._opened
        if channel is None:
            self.ended.set()
            return
        receiver = channel.response_receiver
        try:
            while True:
                data = await receiver.recv()
                if data is None:
                    return
                try:
                    frame = server_frame.decode(data)
                except Exception:
                    return
                if not isinstance(frame, server_frame.ChannelResponse):
                    # The finish: the container's end of it ended.
                    return
                try:
                    item = self._decode(frame.payload)
                except Exception:
                    return
                yield item
        finally:
            receiver.close()
            self.ended.set()


async def carry(
    handle: Handle,
    scope: int,
    channel: int,
    half: Half[In],
    payload: bytes,
    said: AsyncIterable[Out],
    say: Callable[[Out], Awaitable[None]],
) -> None:
    """The rest of a pair the answerer took: this end opens its half with
    `payload` (a half that cannot open is a connection declined: the
    provider's channel is finished with nothing) and everything the
    answerer says goes out on the provider's channel, each item through
    `say`, until the answerer's stream ends or this end's half does (its
    finish, or the scope with it: a provider sends no cancel, and this is
    the outcome that stops this half); then the finish. The answerer's
    stream is let go of either way. What the container sent before its
    half ended stays readable on the half."""
    try:
        own = await handle.send_channel_request(scope, payload)
    except Exception:
        half.open(None)
        return await finish(handle, scope, channel)
    half.open(own)
    stream = aiter(said)
    loop = asyncio.get_running_loop()
    ended = loop.create_task(half.ended.wait())
    try:
        while True:
            following = loop.create_task(_next(stream))
            await asyncio.wait((following, ended), return_when=asyncio.FIRST_COMPLETED)
            if not following.done():
                following.cancel()
                break
            got = following.result()
            if got is None:
                break
            await say(got[0])
    finally:
        ended.cancel()
        closing = getattr(stream, "aclose", None)
        if closing is not None:
            await closing()
    await finish(handle, scope, channel)


async def _next(stream: AsyncIterator[Out]) -> tuple[Out] | None:
    """The next item, boxed, or `None` at the end."""
    try:
        return (await anext(stream),)
    except StopAsyncIteration:
        return None
