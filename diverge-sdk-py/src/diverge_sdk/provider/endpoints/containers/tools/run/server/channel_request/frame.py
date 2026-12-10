"""What a server's channel request frame carries for a tool container
run."""

from __future__ import annotations

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.daemon.request import daemon as daemon_request
from diverge_sdk.shared.containers.fuse import target
from diverge_sdk.shared.containers.fuse.read.request import request as fuse_read_request
from diverge_sdk.shared.containers.fuse.rename.request import request as fuse_rename_request
from diverge_sdk.shared.containers.fuse.setattr.request import request as fuse_setattr_request
from diverge_sdk.shared.containers.fuse.truncate.request import request as fuse_truncate_request
from diverge_sdk.shared.containers.fuse.write.request import request as fuse_write_request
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
    "Daemon",
    "FuseRead",
    "FuseWrite",
    "FuseList",
    "FuseRemove",
    "FuseRename",
    "FuseMkdir",
    "FuseStat",
    "FuseTruncate",
    "FuseSetattr",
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


class Daemon(Strict):
    """A daemon connection the program opened, by the id the provider
    minted. Tag `5`.

    This half is the proxy's, relayed under an id of the provider's.
    What comes back on it is everything the DAEMON says, as
    `shared.containers.daemon.server.Frame`s; its finish is the
    connection closed, and an empty finish is the connection declined.
    See `shared.containers.daemon` for the pair."""

    daemon: daemon_request.Daemon


class FuseRead(Strict):
    """Read a piece of a file the caller mounted live, by the mount's id,
    the file's path in it, an offset and a length. Tag `6`.

    The container's proxy asking on behalf of a FUSE mount: every
    `read(2)` of the file. See `shared.containers.fuse`."""

    fuse_read: fuse_read_request.Request


class FuseWrite(Strict):
    """Write a piece of a file the caller mounted live, in place at an
    offset. Tag `7`. Every `write(2)` of the file."""

    fuse_write: fuse_write_request.Request


class FuseList(Strict):
    """List a directory of a tree the caller mounted live. Tag `8`. Every
    listing in a directory mount: names and kinds."""

    fuse_list: target.Target


class FuseRemove(Strict):
    """Remove a file or an empty directory of such a tree. Tag `9`."""

    fuse_remove: target.Target


class FuseRename(Strict):
    """Rename an entry within such a tree. Tag `10`."""

    fuse_rename: fuse_rename_request.Request


class FuseMkdir(Strict):
    """Make a directory in such a tree. Tag `11`."""

    fuse_mkdir: target.Target


class FuseStat(Strict):
    """What an entry the caller mounted live is: kind, size, mode, owner,
    group and times. Tag `12`.

    Every attribute of a file mount, and every lookup and attribute of an
    entry in a directory mount: a `stat` costs fifty-seven bytes back,
    not the file."""

    fuse_stat: target.Target


class FuseTruncate(Strict):
    """Set a file the caller mounted live to a length. Tag `13`. Every
    `truncate(2)`, `ftruncate(2)` and `O_TRUNC` open."""

    fuse_truncate: fuse_truncate_request.Request


class FuseSetattr(Strict):
    """Set some attributes of an entry the caller mounted live. Tag `14`.
    Every `chmod(2)`, `chown(2)` and `utimensat(2)`."""

    fuse_setattr: fuse_setattr_request.Request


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
    | Daemon
    | FuseRead
    | FuseWrite
    | FuseList
    | FuseRemove
    | FuseRename
    | FuseMkdir
    | FuseStat
    | FuseTruncate
    | FuseSetattr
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
| `5` | `Daemon` |
| `6` | `FuseRead` |
| `7` | `FuseWrite` |
| `8` | `FuseList` |
| `9` | `FuseRemove` |
| `10` | `FuseRename` |
| `11` | `FuseMkdir` |
| `12` | `FuseStat` |
| `13` | `FuseTruncate` |
| `14` | `FuseSetattr` |
| `15` | `Registration` |
| `16` | `OciProve` |

Seventeen. Six are the provider's own asks (whether the caller holds an
image, its manifest and blobs, a write's content, the container's
registration, and the proof that the caller holds the image, the last
two numbered after the rest because they came last) and the rest are
the CONTAINER's, relayed: its database connections, its daemon
connection, and the files the caller mounted live. No tool call
outward: a tool container makes none, and only an agent container asks
the caller's MCP servers; and no dependencies in the registration,
which a tool container never declares."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_OCI_MANIFEST = 0
_OCI_BLOB = 1
_OCI_HAS = 2
_WRITE = 3
_POSTGRES = 4
_DAEMON = 5
_FUSE_READ = 6
_FUSE_WRITE = 7
_FUSE_LIST = 8
_FUSE_REMOVE = 9
_FUSE_RENAME = 10
_FUSE_MKDIR = 11
_FUSE_STAT = 12
_FUSE_TRUNCATE = 13
_FUSE_SETATTR = 14
_REGISTRATION = 15
_OCI_PROVE = 16


def encode(frame: Frame) -> bytes:
    """One byte of tag, then the ask's own bytes: JSON for the OCI asks
    and the registration, four big-endian bytes for a write's or a
    daemon connection's id, the same four then the scope's one byte
    for a database connection, the FUSE vocabulary's own bytes for the FUSE asks.
    A FUSE id or path too long for its prefix raises the FUSE
    vocabulary's error."""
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
    if isinstance(frame, Daemon):
        return tagged(_DAEMON, daemon_request.encode(frame.daemon))
    if isinstance(frame, FuseRead):
        return tagged(_FUSE_READ, fuse_read_request.encode(frame.fuse_read))
    if isinstance(frame, FuseWrite):
        return tagged(_FUSE_WRITE, fuse_write_request.encode(frame.fuse_write))
    if isinstance(frame, FuseList):
        return tagged(_FUSE_LIST, target.encode_target(frame.fuse_list))
    if isinstance(frame, FuseRemove):
        return tagged(_FUSE_REMOVE, target.encode_target(frame.fuse_remove))
    if isinstance(frame, FuseRename):
        return tagged(_FUSE_RENAME, fuse_rename_request.encode(frame.fuse_rename))
    if isinstance(frame, FuseMkdir):
        return tagged(_FUSE_MKDIR, target.encode_target(frame.fuse_mkdir))
    if isinstance(frame, FuseStat):
        return tagged(_FUSE_STAT, target.encode_target(frame.fuse_stat))
    if isinstance(frame, FuseTruncate):
        return tagged(_FUSE_TRUNCATE, fuse_truncate_request.encode(frame.fuse_truncate))
    if isinstance(frame, FuseSetattr):
        return tagged(_FUSE_SETATTR, fuse_setattr_request.encode(frame.fuse_setattr))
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
    if tag == _DAEMON:
        return Daemon(daemon=daemon_request.decode(rest))
    if tag == _FUSE_READ:
        return FuseRead(fuse_read=fuse_read_request.decode(rest))
    if tag == _FUSE_WRITE:
        return FuseWrite(fuse_write=fuse_write_request.decode(rest))
    if tag == _FUSE_LIST:
        return FuseList(fuse_list=target.decode_target(rest))
    if tag == _FUSE_REMOVE:
        return FuseRemove(fuse_remove=target.decode_target(rest))
    if tag == _FUSE_RENAME:
        return FuseRename(fuse_rename=fuse_rename_request.decode(rest))
    if tag == _FUSE_MKDIR:
        return FuseMkdir(fuse_mkdir=target.decode_target(rest))
    if tag == _FUSE_STAT:
        return FuseStat(fuse_stat=target.decode_target(rest))
    if tag == _FUSE_TRUNCATE:
        return FuseTruncate(fuse_truncate=fuse_truncate_request.decode(rest))
    if tag == _FUSE_SETATTR:
        return FuseSetattr(fuse_setattr=fuse_setattr_request.decode(rest))
    if tag == _REGISTRATION:
        return Registration(registration=registration_request.decode(rest))
    if tag == _OCI_PROVE:
        return OciProve(oci_prove=oci_prove_request.decode(rest))
    raise DecodeError("unexpected_tag", tag)
