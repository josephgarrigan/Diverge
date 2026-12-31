"""What a client's request frame carries for an image push."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.shared.platform import Some
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Push an image into the caller's Store on the provider: the `Image`
    (its digest, and the references under which its bytes may be
    fetched, the same a run names). What the caller comes to own is the
    digest, and the bytes the provider holds under it, verified; the
    references are only locators, and a push with none takes the image
    from the caller, or not at all.

    Zero or more `blob` answers, one per blob pulled from the caller,
    then exactly one of `pushed`, `exists`, a refusal and `error`, then
    the finish. JSON after the tag, as `images.read` and the runs carry
    an `Image`: its references are absent when there are none."""

    image: Image
    """The image to push."""
    platforms: Some
    """The platforms to hold of it: one or more, each once, each a
    platform string. Each is in the image, or the push is
    `platform_not_found`; all are fetched and verified, or none; a
    platform is held whether or not the provider could run it; and for a
    digest the caller owns already the platforms not held yet are added,
    `exists` only when every platform named was held."""


TAG = 17
"""This frame's tag among the scope-opening requests. See the table in
`provider.endpoints`."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> Frame:
    """The tag checked, then the JSON parsed."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return value_of(Frame, rest)
