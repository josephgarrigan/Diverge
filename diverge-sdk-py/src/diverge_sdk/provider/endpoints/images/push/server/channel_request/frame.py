"""What a server's channel request frame carries for an image push."""

from __future__ import annotations

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.oci.blob.request import request as blob
from diverge_sdk.shared.containers.oci.manifest.request import request as manifest
from diverge_sdk.shared.containers.oci.prove.request import request as prove
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "OciManifest", "OciBlob", "OciProve", "encode", "decode"]


class OciManifest(Strict):
    """A manifest by digest: at most one frame, the media type and the
    bytes, then the finish; the empty finish is a digest not held.
    Tag `0`."""

    oci_manifest: manifest.Request


class OciBlob(Strict):
    """A blob by digest: its bytes as zero or more frames, each
    appending, then the finish. Tag `1`."""

    oci_blob: blob.Request


class OciProve(Strict):
    """The proof over the image: one frame of 32 bytes, or the empty
    finish for not held. Tag `2`."""

    oci_prove: prove.Request


Frame = OciManifest | OciBlob | OciProve
"""What a provider asks a caller for while it takes a pushed image from
it: three of the asks of `shared.containers.oci`, each with the run's
own request body and the run's own answer.

| tag | asks for |
|-----|----------|
| `0` | `oci_manifest` |
| `1` | `oci_blob` |
| `2` | `oci_prove` |

In order: a manifest for the request's digest, and for the platform
manifest when that is an index; a blob for each one the provider does
not hold; and exactly one proof, always, last."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

OCI_MANIFEST = 0
OCI_BLOB = 1
OCI_PROVE = 2


def encode(frame: Frame) -> bytes:
    """A tag, then the ask's own JSON."""
    if isinstance(frame, OciManifest):
        return tagged(OCI_MANIFEST, manifest.encode(frame.oci_manifest))
    if isinstance(frame, OciBlob):
        return tagged(OCI_BLOB, blob.encode(frame.oci_blob))
    return tagged(OCI_PROVE, prove.encode(frame.oci_prove))


def decode(data: bytes) -> Frame:
    """The tag, then the ask parsed as what it promised; a tag that is
    none of the three is `unexpected_tag`."""
    tag, rest = split_tag(data)
    if tag == OCI_MANIFEST:
        return OciManifest(oci_manifest=value_of(manifest.Request, rest))
    if tag == OCI_BLOB:
        return OciBlob(oci_blob=value_of(blob.Request, rest))
    if tag == OCI_PROVE:
        return OciProve(oci_prove=value_of(prove.Request, rest))
    raise DecodeError("unexpected_tag", tag)
