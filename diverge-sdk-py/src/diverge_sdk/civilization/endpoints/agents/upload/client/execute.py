"""Sending the files and hearing the answer."""

from __future__ import annotations

from diverge_sdk.civilization.client import upload
from diverge_sdk.civilization.client.upload import UploadError
from diverge_sdk.wire.client.handle import Handle

from ..server import channel_request, response
from . import request

__all__ = ["UploadError", "execute"]


async def execute(handle: Handle, frame: request.Frame, source: upload.Source) -> response.Frame:
    """Send the request, answer every content channel the civilization opens
    from `source` (asked with the file's path as the request named it, or
    `None` for a file upload) and hand back the civilization's one answer,
    whichever it is: see `response.Frame`, and `civilization.client.upload` for
    the exchange. An upload that got no answer is the `UploadError`."""
    return await upload.execute(handle, frame, request.encode, _ask, response.decode, source)


def _ask(payload: bytes) -> str | None:
    """The content ask, read: which file."""
    return channel_request.decode(payload).path
