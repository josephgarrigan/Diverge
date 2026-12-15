"""What a server's response frame carries for a tool container run."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.containers.response.volume_fuse_served import VolumeFuseServed
from diverge_sdk.shared.containers.response.volume_held import VolumeHeld
from diverge_sdk.shared.containers.response.volume_mode import VolumeMode
from diverge_sdk.shared.containers.response.volume_mount_unsupported import VolumeMountUnsupported
from diverge_sdk.shared.containers.response.volume_mounted import VolumeMounted
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .id import Id

__all__ = [
    "Frame",
    "FRAME",
    "IdVariant",
    "VolumeHeldVariant",
    "VolumeMountedVariant",
    "VolumeFuseServedVariant",
    "VolumeMountUnsupportedVariant",
    "VolumeModeVariant",
    "ErrorVariant",
    "ACTIVE",
    "INACTIVE",
    "encode",
    "decode",
]


class IdVariant(Strict):
    """The container's id, and its MCP server's name. Tag `0`. Arrives
    once, whenever the provider has it: after the container's program
    registered, since the name is read then. See `Id`."""

    id: Id


class VolumeHeldVariant(Strict):
    """The run was refused: a volume it names is under a stat, a read, a
    write, a filetree, an edit or a delete. Tag `1`.

    The first and only response of its scope; the finish follows.
    Nothing was fetched and nothing was deployed."""

    volume_held: VolumeHeld


class VolumeMountedVariant(Strict):
    """The run was refused: a running container has a volume it names,
    and the provider mounts a volume of that mode once. Tag `2`.

    The first and only response of its scope; the finish follows.
    Nothing was fetched and nothing was deployed."""

    volume_mounted: VolumeMounted


class VolumeFuseServedVariant(Strict):
    """The run was refused: a FUSE serve has a volume it names, and the
    provider does not mount a volume of that mode beside one. Tag `3`.

    The first and only response of its scope; the finish follows.
    Nothing was fetched and nothing was deployed."""

    volume_fuse_served: VolumeFuseServed


class VolumeMountUnsupportedVariant(Strict):
    """The run was refused: the provider does not mount a volume of the
    mode a volume it names is in. Tag `4`.

    The first and only response of its scope; the finish follows.
    Nothing was fetched and nothing was deployed."""

    volume_mount_unsupported: VolumeMountUnsupported


class VolumeModeVariant(Strict):
    """The run was refused: a volume it names is not in the mode the
    mount means it to have. Tag `5`.

    The first and only response of its scope; the finish follows.
    Nothing was fetched and nothing was deployed, and the volume is as
    it was."""

    volume_mode: VolumeMode


class ErrorVariant(Strict):
    """A failure. Tag `6`.

    The container is not running and will not be: the image would not
    pull, the container would not start, whatever the provider knows. It
    is the one variant that ends the scope rather than adding to it. See
    `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = (
    IdVariant
    | VolumeHeldVariant
    | VolumeMountedVariant
    | VolumeFuseServedVariant
    | VolumeMountUnsupportedVariant
    | VolumeModeVariant
    | ErrorVariant
    | Literal["active", "inactive", "unsupported", "proof_failed"]
)
"""A run's answer: the container's id, then the proxy's word whenever
the container goes active and inactive, for as long as the scope lives,
or the volume that refused it, or a failure.

A payload leads with one byte saying which (`0` id, `1` volume_held,
`2` volume_mounted, `3` volume_fuse_served, `4`
volume_mount_unsupported, `5` volume_mode, `6` error, `7` active, `8`
inactive, `9` unsupported, `10` proof_failed) and the rest is that
variant's own JSON, or nothing: the four bare words carry nothing after
the byte.

- `"active"` (tag `7`): an exchange is in flight where none was. The
  proxy's word that the container is serving until the matching
  `"inactive"`. After the id, never twice without an `"inactive"`
  between.
- `"inactive"` (tag `8`): the last exchange in flight has been
  answered: the container is idle. Never without an `"active"` before
  it.
- `"unsupported"` (tag `9`): the run was refused, the provider runs no
  containers (see `containers` of the provider's `Capabilities`). The
  first and only response of its scope; the finish follows.
- `"proof_failed"` (tag `10`): the run was refused: the provider took
  the image from the caller, and the caller did not prove that it holds
  it (the nonce check of `shared.containers.oci.prove` failed: a proof
  that differs from the provider's own, the empty finish, or a malformed
  answer). The first and only response of its scope; the finish
  follows, and the provider removed what the attempt brought in.

| the scope | means |
|-----------|-------|
| an id, then quiet, and stays open | the container is running, and no exchange has been in flight |
| an id, an active, and stays open | the container is running and serving: one or more MCP exchanges are in flight |
| ...an active, an inactive, and stays open | the last in flight has been answered; the container is idle until the next |
| a volume refusal, then a finish | it never started: the volume is held, mounted, FUSE served, of a mode the provider does not mount, or not in the mode its mount names |
| unsupported, then a finish | it never started: the provider runs no containers |
| proof failed, then a finish | it never started: the caller supplied the image and did not prove it holds it |
| an error, then a finish | it never came up, or it is gone |
| a finish, with no error | the run is over: a cancel, or the container's own end |

A mount states the mode it means the volume to have, and a volume in
another mode refuses the run, before anything is fetched or deployed.
Who else may hold the volume meanwhile is the provider's capability for
the volume's mode, stated in its `info`. Each refusal is its own
variant, because a caller acts on it differently from a failure.

The proxy marks the activity, and only the proxy can. An exchange is
one of the four MCP calls a caller opens into the container
(`tools/list`, `resources/list`, `tools/call`, `resources/read`);
notifications are no exchange. The proxy counts them in flight and the
provider relays `"active"` when the count goes from none to one and
`"inactive"` when it goes from one to none. Everything else a caller
reads from the container is a channel it opens. The id says that the
container's program answered its registration and that its MCP server
answered one `initialize`, since the name is read from that answer, and
it says no more: a provider knows when a CONTAINER has started, and not
what the thing inside it does after. The channels find out, one exchange
at a time."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_ID = 0
_VOLUME_HELD = 1
_VOLUME_MOUNTED = 2
_VOLUME_FUSE_SERVED = 3
_VOLUME_MOUNT_UNSUPPORTED = 4
_VOLUME_MODE = 5
_ERROR = 6

ACTIVE = 7
"""Tag for `"active"`. Public, so a relay writes the one byte that is
the whole frame."""

INACTIVE = 8
"""Tag for `"inactive"`. Public, so a relay writes the one byte that is
the whole frame."""

_UNSUPPORTED = 9
_PROOF_FAILED = 10

_BARE = {"active": ACTIVE, "inactive": INACTIVE, "unsupported": _UNSUPPORTED, "proof_failed": _PROOF_FAILED}


def encode(frame: Frame) -> bytes:
    """The tag, then the variant's JSON; the bare words are the tag
    alone."""
    if isinstance(frame, str):
        return tagged(_BARE[frame])
    if isinstance(frame, IdVariant):
        return tagged(_ID, json(frame.id))
    if isinstance(frame, VolumeHeldVariant):
        return tagged(_VOLUME_HELD, json(frame.volume_held))
    if isinstance(frame, VolumeMountedVariant):
        return tagged(_VOLUME_MOUNTED, json(frame.volume_mounted))
    if isinstance(frame, VolumeFuseServedVariant):
        return tagged(_VOLUME_FUSE_SERVED, json(frame.volume_fuse_served))
    if isinstance(frame, VolumeMountUnsupportedVariant):
        return tagged(_VOLUME_MOUNT_UNSUPPORTED, json(frame.volume_mount_unsupported))
    if isinstance(frame, VolumeModeVariant):
        return tagged(_VOLUME_MODE, json(frame.volume_mode))
    return tagged(_ERROR, shared_error.encode(frame.error))


def decode(data: bytes) -> Frame:
    """The frame out of its payload, each variant parsed by its model: an
    empty one, a tag that is none of the eleven, or a body that does not
    parse is the `DecodeError`."""
    tag, rest = split_tag(data)
    if tag == _ID:
        return IdVariant(id=parse(Id, rest))
    if tag == _VOLUME_HELD:
        return VolumeHeldVariant(volume_held=parse(VolumeHeld, rest))
    if tag == _VOLUME_MOUNTED:
        return VolumeMountedVariant(volume_mounted=parse(VolumeMounted, rest))
    if tag == _VOLUME_FUSE_SERVED:
        return VolumeFuseServedVariant(volume_fuse_served=parse(VolumeFuseServed, rest))
    if tag == _VOLUME_MOUNT_UNSUPPORTED:
        return VolumeMountUnsupportedVariant(volume_mount_unsupported=parse(VolumeMountUnsupported, rest))
    if tag == _VOLUME_MODE:
        return VolumeModeVariant(volume_mode=parse(VolumeMode, rest))
    if tag == _ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == ACTIVE:
        return "active"
    if tag == INACTIVE:
        return "inactive"
    if tag == _UNSUPPORTED:
        return "unsupported"
    if tag == _PROOF_FAILED:
        return "proof_failed"
    raise DecodeError("unexpected_tag", tag)
