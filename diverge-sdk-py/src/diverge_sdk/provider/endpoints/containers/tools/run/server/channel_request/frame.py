"""What a server's channel request frame carries for a tool container
run."""

from __future__ import annotations

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.civilization.request import civilization as civilization_request
from diverge_sdk.shared.containers.oci.blob.request import request as oci_blob_request
from diverge_sdk.shared.containers.oci.has.request import request as oci_has_request
from diverge_sdk.shared.containers.oci.manifest.request import request as oci_manifest_request
from diverge_sdk.shared.containers.oci.prove.request import request as oci_prove_request
from diverge_sdk.shared.containers.postgres.request import connect as connect_request
from diverge_sdk.shared.containers.registration.request import request as registration_request
from diverge_sdk.shared.containers.write_bytes.request import request as write_bytes_request
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = [
    "Frame",
    "FRAME",
    "OciManifest",
    "OciBlob",
    "OciHas",
    "Write",
    "Postgres",
    "Civilization",
    "Registration",
    "OciProve",
    "encode",
    "decode",
]


class OciManifest(Strict):
    """A manifest of the run's image, by digest. Tag `0`.

    Opened when the provider takes the image from the caller, and opened
    by the container RUNTIME's appetite rather than the provider's: the
    provider's registry serves the pull, and a manifest its store does
    not hold becomes one of these. See `shared.containers.oci`."""

    oci_manifest: oci_manifest_request.Request


class OciBlob(Strict):
    """A blob of the run's image, by digest. Tag `1`. The other half of a
    pull; see `shared.containers.oci`."""

    oci_blob: oci_blob_request.Request


class OciHas(Strict):
    """Whether the caller holds an image, and under what name. Tag `2`.

    Carries the run's own `Image`, its digest and its references. Opened
    by a provider that would take the image from the caller, before it
    asks for anything of it; see `shared.containers.oci.has`."""

    oci_has: oci_has_request.Request


class Write(Strict):
    """Send the content for a write. Tag `3`.

    Opened in answer to a write the caller started. A write cannot carry
    its own content (only a responder can finish a channel), so the
    bytes travel as responses on this one. See
    `shared.containers.write_bytes`."""

    write: write_bytes_request.Request


class Postgres(Strict):
    """The provider's half of a database connection the container
    opened. Tag `4`. The id the provider minted, and the scope the
    container's driver dialled: the caller takes the scope from here.

    What comes back is everything the database says; the caller opens
    the other half, or declines. See `shared.containers.postgres`."""

    postgres: connect_request.Connect


class Civilization(Strict):
    """A civilization connection the program opened, by the id the provider
    minted. Tag `5`.

    This half is the proxy's, relayed under an id of the provider's.
    What comes back on it is everything the CIVILIZATION says, as
    `shared.containers.civilization.server.Frame`s; its finish is the
    connection closed, and an empty finish is the connection declined.
    See `shared.containers.civilization` for the pair."""

    civilization: civilization_request.Civilization


class Registration(Strict):
    """Register the container: hold it to the permissions it declared.
    Tag `15`.

    Opened once, after the proxy's `Begun` carried a non-empty list of
    permissions, and before the id; its dependencies are empty, since a
    tool container declares none, where an agent container's
    registration carries both. Answered once, deployed or why not, and
    the id follows a deploy. See `shared.containers.registration`."""

    registration: registration_request.Request


class OciProve(Strict):
    """The proof that the caller holds the image it supplied: the nonce
    check. Tag `16`.

    Opened last, once, whenever the provider took the run's image from
    the caller (whether or not it pulled any byte of it) and never for an
    image from the caller's Store or from a registry. Answered with one
    frame of 32 bytes, or the empty finish for not held; a proof that
    differs from the provider's own fails the run with `proof_failed`.
    See `shared.containers.oci.prove`."""

    oci_prove: oci_prove_request.Request


Frame = (
    OciManifest
    | OciBlob
    | OciHas
    | Write
    | Postgres
    | Civilization
    | Registration
    | OciProve
)
"""What a provider asks a caller for while a tool container runs.

A payload leads with one byte saying which, and the rest is that
variant's own bytes.

| tag | asks for |
|-----|----------|
| `0` | `OciManifest` |
| `1` | `OciBlob` |
| `2` | `OciHas` |
| `3` | `Write` |
| `4` | `Postgres` |
| `5` | `Civilization` |
| `6` | unused |
| `7` | unused |
| `8` | unused |
| `9` | unused |
| `10` | unused |
| `11` | unused |
| `12` | unused |
| `13` | unused |
| `14` | unused |
| `15` | `Registration` |
| `16` | `OciProve` |

Eight. Six are the provider's own asks (whether the caller holds an image, its
manifest and blobs, a write's content, the container's registration, and the
proof that the caller holds the image, the last two numbered after the rest
because they came last) and the rest are the CONTAINER's, relayed: its database
connections and its civilization connection. The unused tags once carried what a
mount asked of the caller, and are never given to another request. No tool call
outward: a tool container makes none, and only an agent container asks the
caller's MCP servers; and no dependencies in the registration,
which a tool container never declares."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_OCI_MANIFEST = 0
_OCI_BLOB = 1
_OCI_HAS = 2
_WRITE = 3
_POSTGRES = 4
_CIVILIZATION = 5
_REGISTRATION = 15
_OCI_PROVE = 16


def encode(frame: Frame) -> bytes:
    """One byte of tag, then the ask's own bytes: JSON for the OCI asks
    and the registration, four big-endian bytes for a write's or a
    civilization connection's id, the same four then the scope's one byte
    for a database connection."""
    if isinstance(frame, OciManifest):
        return tagged(_OCI_MANIFEST, oci_manifest_request.encode(frame.oci_manifest))
    if isinstance(frame, OciBlob):
        return tagged(_OCI_BLOB, oci_blob_request.encode(frame.oci_blob))
    if isinstance(frame, OciHas):
        return tagged(_OCI_HAS, oci_has_request.encode(frame.oci_has))
    if isinstance(frame, Write):
        return tagged(_WRITE, write_bytes_request.encode(frame.write))
    if isinstance(frame, Postgres):
        return tagged(_POSTGRES, connect_request.encode_connect(frame.postgres))
    if isinstance(frame, Civilization):
        return tagged(_CIVILIZATION, civilization_request.encode(frame.civilization))
    if isinstance(frame, Registration):
        return tagged(_REGISTRATION, registration_request.encode(frame.registration))
    return tagged(_OCI_PROVE, oci_prove_request.encode(frame.oci_prove))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: an empty one, a tag that names no
    ask, or a body that will not read is the `DecodeError`."""
    tag, rest = split_tag(data)
    try:
        return _decode(tag, rest)
    except DecodeError:
        raise
    except Exception as cause:
        raise DecodeError("body") from cause


def _decode(tag: int, rest: bytes) -> Frame:
    if tag == _OCI_MANIFEST:
        return OciManifest(oci_manifest=oci_manifest_request.decode(rest))
    if tag == _OCI_BLOB:
        return OciBlob(oci_blob=oci_blob_request.decode(rest))
    if tag == _OCI_HAS:
        return OciHas(oci_has=oci_has_request.decode(rest))
    if tag == _WRITE:
        return Write(write=write_bytes_request.decode(rest))
    if tag == _POSTGRES:
        return Postgres(postgres=connect_request.decode_connect(rest))
    if tag == _CIVILIZATION:
        return Civilization(civilization=civilization_request.decode(rest))
    if tag == _REGISTRATION:
        return Registration(registration=registration_request.decode(rest))
    if tag == _OCI_PROVE:
        return OciProve(oci_prove=oci_prove_request.decode(rest))
    raise DecodeError("unexpected_tag", tag)
