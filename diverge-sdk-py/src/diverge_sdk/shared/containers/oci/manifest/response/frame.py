"""The manifest, whole."""

from __future__ import annotations

from dataclasses import dataclass

from diverge_sdk.wire.decode import DecodeError, text, value

from .error import EncodeError

__all__ = ["Frame", "encode", "decode"]

_MEDIA_TYPE_LEN = 2
"""The bytes the media type's length occupies."""


@dataclass(frozen=True, slots=True)
class Frame:
    """A manifest's media type and its bytes, in one frame. The media
    type rides along because it is not recoverable from the bytes; the
    bytes are the manifest verbatim (the digest is of these bytes, so
    nothing may re-serialize them).

    On the wire, two parts: the media type's byte length as two bytes,
    big-endian, then the media type, then everything after it the
    manifest's bytes."""

    media_type: str
    """The manifest's media type:
    `application/vnd.oci.image.manifest.v1+json`, an index's, or the
    Docker equivalents."""
    body: bytes
    """The manifest's bytes, verbatim."""


def encode(frame: Frame) -> bytes:
    """The frame as its payload: the media type's length, the media
    type, the manifest's bytes. A media type longer than 65535 bytes is
    the `EncodeError`."""
    media_type = frame.media_type.encode("utf-8")
    if len(media_type) > 0xFFFF:
        raise EncodeError(len(media_type))
    return len(media_type).to_bytes(_MEDIA_TYPE_LEN, "big") + media_type + frame.body


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the length, the media type, the rest.
    Too short for the length, too short for the media type it names, or
    a media type that is not UTF-8 is the `body` error."""
    if len(data) < _MEDIA_TYPE_LEN:
        raise DecodeError("body")
    length = int.from_bytes(data[:_MEDIA_TYPE_LEN], "big")
    rest = data[_MEDIA_TYPE_LEN:]
    if len(rest) < length:
        raise DecodeError("body")
    return Frame(media_type=text(rest[:length]), body=value(rest[length:]))
