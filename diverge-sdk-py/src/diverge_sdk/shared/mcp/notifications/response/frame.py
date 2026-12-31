"""What arrives on a notification channel."""

from __future__ import annotations

from typing import Annotated, Literal

from mcp_types import ErrorData, ServerNotification
from pydantic import PlainSerializer, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.wire.decode import DecodeError, over, split_tag, value_of
from diverge_sdk.wire.encode import tagged

from ..._json import dump, plain
from .notification import NOTIFICATION, CustomNotification, Notification

__all__ = ["Frame", "FRAME", "NotificationVariant", "ErrorVariant", "encode", "decode"]


class NotificationVariant(Strict):
    """One notification, as the server sent it. Tag `0`."""

    notification: Annotated[Notification, PlainSerializer(plain)]


class ErrorVariant(Strict):
    """The stream ended early, and this is why. Tag `1`. MCP's
    `ErrorData` rather than `shared.error.Error`: what is relayed is an
    MCP server's failure, and a JSON-RPC code is content rather than
    detail."""

    error: Annotated[ErrorData, PlainSerializer(plain)]


Frame = NotificationVariant | ErrorVariant | Literal["too_large"]
"""One thing the server said on its own account, or the reason it will
say nothing further.

A payload leads with one byte saying which (`0` for the notification,
`1` for the error) and the rest is that variant's own JSON. Unlike the
other four, this carries a frame per notification for as long as the
channel lives. Nothing terminates it in the payload: the channel's own
finish says there will be no more. An error is the last thing on it: a
caller that can no longer keep the stream open says so here rather
than finishing in silence.

`"too_large"` (tag `2`, nothing after it): one notification, over
`MAX_VALUE_SIZE` and not sent. The stream goes on. One sent over the limit
all the same is read as this.
"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

NOTIFICATION_TAG = 0
"""Tag for the notification."""
ERROR = 1
"""Tag for the error."""
TOO_LARGE = 2
"""Tag for `"too_large"`."""


def encode(frame: Frame) -> bytes:
    """The tag, then the variant's own JSON, as rmcp writes it."""
    if frame == "too_large":
        return tagged(TOO_LARGE)
    if isinstance(frame, NotificationVariant):
        return tagged(NOTIFICATION_TAG, dump(frame.notification))
    return tagged(ERROR, dump(frame.error))


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON.
    A tag that names no variant is the `unexpected_tag` `DecodeError`."""
    tag, rest = split_tag(data)
    if over(rest):
        return "too_large"
    if tag == NOTIFICATION_TAG:
        notification: ServerNotification | CustomNotification = value_of(NOTIFICATION, rest)
        return NotificationVariant(notification=notification)
    if tag == ERROR:
        return ErrorVariant(error=value_of(ErrorData, rest))
    if tag == TOO_LARGE:
        return "too_large"
    raise DecodeError("unexpected_tag", tag)
