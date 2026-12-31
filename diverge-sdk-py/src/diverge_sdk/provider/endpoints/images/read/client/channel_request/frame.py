"""The channels a caller opens on a read scope."""

from __future__ import annotations

from typing import Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.oci.blob.request import request as blob
from diverge_sdk.shared.containers.oci.manifest.request import request as manifest
from diverge_sdk.shared.containers.oci.prove.request import request as prove
from diverge_sdk.wire import cancel
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import tagged

__all__ = [
    "Frame",
    "FRAME",
    "OciManifest",
    "OciBlob",
    "OciProve",
    "OciBlobCancel",
    "CANCELS",
    "encode",
    "decode",
]


class OciManifest(Strict):
    """A manifest the scope's image reaches, by digest. Tag `0`. Answered
    with at most one frame, the media type and the bytes, then the
    finish; the empty finish for a digest the image does not reach."""

    oci_manifest: manifest.Request


class OciBlob(Strict):
    """A blob the scope's image reaches, by digest. Tag `1`. Answered
    with its pieces, each appending, then the finish; this channel has a
    cancel of its own, `OciBlobCancel`."""

    oci_blob: blob.Request


class OciProve(Strict):
    """The proof over the scope's image, under the ask's platform and
    nonce. Tag `2`. One frame of 32 bytes, or the empty finish for a
    platform that breaks `oci.prove`'s rule."""

    oci_prove: prove.Request


class OciBlobCancel(Strict):
    """The cancel of one `oci_blob` channel, by its number in this end's
    numbering. Tag `9`, then the number, a `u32` big-endian. It needs no
    room and is acted on where it arrives: a bare finish answers it, and
    the blob's channel ends with its finish and nothing more."""

    oci_blob_cancel: int = Field(ge=0, le=0xFFFFFFFF)


Frame = (
    OciManifest
    | OciBlob
    | OciProve
    | Literal["cancel"]
    | Literal["info"]
    | Literal["icon_svg"]
    | Literal["icon_512"]
    | Literal["icon_64"]
    | Literal["enough"]
    | OciBlobCancel
)
"""What a caller asks for on a read scope answered held: three of the
asks of `shared.containers.oci`, each over the scope's image, the cancel
that ends the scope, the image's own document, its three icons, a
civilization's `enough`, and a blob's cancel.

| tag | asks for |
|-----|----------|
| `0` | `oci_manifest` |
| `1` | `oci_blob` |
| `2` | `oci_prove` |
| `3` | `cancel`: the scope's cancel; a bare finish answers its channel, then the scope's finish |
| `4` | `info`: one frame, the image's `/.diverge/DIVERGE.md` parsed, that it ships none, an error, or that it is too large |
| `5` | `icon_svg`: one frame, the image's `/.diverge/icon.svg`, that there is none, an error, or that it is too large |
| `6` | `icon_512`: the same, of `/.diverge/icon-512.png` |
| `7` | `icon_64`: the same, of `/.diverge/icon-64.png` |
| `8` | `enough`: a civilization looks no further, lets go of every source it has not kept and settles the scope; answered with the finish alone. A provider, which looks once, does nothing |
| `9` | `oci_blob_cancel` |

Each ask but the two cancels and `enough` is the tag, then the ask's
own JSON, or the tag alone."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

OCI_MANIFEST = 0
OCI_BLOB = 1
OCI_PROVE = 2
CANCEL = 3
INFO = 4
ICON_SVG = 5
ICON_512 = 6
ICON_64 = 7
ENOUGH = 8
OCI_BLOB_CANCEL = 9

_BARE: dict[str, int] = {
    "cancel": CANCEL,
    "info": INFO,
    "icon_svg": ICON_SVG,
    "icon_512": ICON_512,
    "icon_64": ICON_64,
    "enough": ENOUGH,
}

_BY_TAG: dict[int, Literal["cancel", "info", "icon_svg", "icon_512", "icon_64", "enough"]] = {
    CANCEL: "cancel",
    INFO: "info",
    ICON_SVG: "icon_svg",
    ICON_512: "icon_512",
    ICON_64: "icon_64",
    ENOUGH: "enough",
}

CANCELS: cancel.Cancels = cancel.scope(CANCEL).with_channels(((OCI_BLOB, OCI_BLOB_CANCEL),))
"""What the request says of cancels (see `wire.cancel`): `cancel` ends
its scope, and an `oci_blob` channel has a cancel of its own."""


def encode(frame: Frame) -> bytes:
    """One byte of tag, then the ask's own JSON; the cancel, the info,
    the three icons and `enough` are the tag alone; a blob's cancel, the
    tag and the channel's number."""
    if isinstance(frame, OciManifest):
        return tagged(OCI_MANIFEST, manifest.encode(frame.oci_manifest))
    if isinstance(frame, OciBlob):
        return tagged(OCI_BLOB, blob.encode(frame.oci_blob))
    if isinstance(frame, OciProve):
        return tagged(OCI_PROVE, prove.encode(frame.oci_prove))
    if isinstance(frame, OciBlobCancel):
        return cancel.channel_cancel(OCI_BLOB_CANCEL, frame.oci_blob_cancel)
    return tagged(_BARE[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the ask's JSON, the
    channel's number for a blob's cancel, or nothing. A blob's cancel too
    short to hold a number is the `body` error; a tag that names no
    variant, `unexpected_tag`."""
    tag, rest = split_tag(data)
    if tag == OCI_MANIFEST:
        return OciManifest(oci_manifest=value_of(manifest.Request, rest))
    if tag == OCI_BLOB:
        return OciBlob(oci_blob=value_of(blob.Request, rest))
    if tag == OCI_PROVE:
        return OciProve(oci_prove=value_of(prove.Request, rest))
    if tag == OCI_BLOB_CANCEL:
        channel = cancel.channel_of(data)
        if channel is None:
            raise DecodeError("body")
        return OciBlobCancel(oci_blob_cancel=channel)
    bare = _BY_TAG.get(tag)
    if bare is None:
        raise DecodeError("unexpected_tag", tag)
    return bare
