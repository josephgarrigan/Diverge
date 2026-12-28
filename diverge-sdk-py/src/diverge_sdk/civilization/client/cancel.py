"""A scope's cancel."""

from __future__ import annotations

from diverge_sdk.wire.client.handle import Handle, SendError

__all__ = ["Cancel"]

_CANCEL = b"\x00"
"""The one byte every cancellable civilization scope's cancel is: the tag of
the scope's one channel request, which carries nothing."""


class Cancel:
    """A scope's cancel, held beside its stream or its pending answer: a
    logs watch, a list kept open, a message not yet taken. One channel
    request, the one byte `0`, on the scope. It needs no room and never
    waits; the civilization acts on it where it arrives, answers its channel
    with a bare finish, sends nothing more on the scope, and finishes it,
    and what was sent before the cancel arrived stands. A scope already
    finished is nothing to cancel, and is not an error; a scope already
    cancelled, by this or by a reader let go of, is not cancelled twice.

    Closing the stream before its finish sends the same cancel of its own
    accord (see `wire.cancel`): this is for a caller that wants the scope
    ended while it goes on reading what was sent before."""

    __slots__ = ("_handle", "_scope")

    def __init__(self, handle: Handle, scope: int) -> None:
        self._handle = handle
        self._scope = scope

    @property
    def scope(self) -> int:
        """The scope's number: what a channel this side opens on it
        names."""
        return self._scope

    async def cancel(self) -> None:
        """Ask the civilization to finish the scope. A connection gone is the
        `SendError` it is."""
        try:
            channel = await self._handle.send_channel_request(self._scope, _CANCEL)
        except SendError as error:
            if error.kind == "scope":
                return
            raise
        # The cancel's own channel is answered by its bare finish, read by
        # nobody.
        channel.response_receiver.close()
