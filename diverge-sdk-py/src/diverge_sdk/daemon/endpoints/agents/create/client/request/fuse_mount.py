"""One file, or one directory, of a provider's volume served live into
the agent's container, across the daemon."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.daemon.endpoints.daemons.id import DaemonId
from diverge_sdk.provider.endpoints.volumes.mode import Mode
from diverge_sdk.shared.identity import Identity

__all__ = ["FuseMount"]


class FuseMount(Model):
    """A file or a directory in a volume of some provider the daemon
    knows, mounted into the agent's container over FUSE: which provider,
    which of its volumes, where in it, and where it appears in the
    container. Which of the two it is, is which list of the create it is
    on.

    Any provider's volume, the daemon between: a FUSE mount is how a
    container reaches a volume that is not its own provider's. The daemon
    holds the volume served on its provider (the provider protocol's
    `volumes.fuse_serve`) and answers the container's provider, which
    relays the mount's asks, by forwarding each ask and each answer as it
    is. Every mount names its own provider; the daemon opens one FUSE
    serve per distinct provider and volume for the agent's life.

    Every one is mounted before the agent runs: the mount point is the
    file or the directory itself, made if absent with every missing
    parent; nothing copies the contents in or reads them back, and
    nothing is buffered: every stat, read, write, truncation, change of
    attributes, listing, removal, rename and new directory is one ask,
    answered from the volume in place.

    The volume's mode: a persistent volume changes in place; an ephemeral
    one is served on a layer of the FUSE serve's own, at most
    `overlay_disk` bytes, gone with the agent; a read-only one refuses
    every change. The volume is held for the run's life, from the start of
    the agent's container until its run ends; a serve the provider
    refuses at a start is the start's error, kept in the agent's log.

    A FILE mount is one regular file that can be overwritten in place but
    never deleted, moved or replaced by a rename; a DIRECTORY mount is a
    whole tree, whose root alone is fixed.

    A volume on another daemon: `daemon` names this daemon's record of a
    remote daemon, and `route` the records beyond it. Naming one takes
    the daemons grant's `relay` over the record and nothing else here;
    the rest is the other daemon's to judge. The record and the route are
    fixed at the create, and the record is not deleted while the agent or
    the template that names it exists.

    A serve that ends before the run does ends the run as failed, its
    reason `mount_lost`."""

    daemon: DaemonId | None = Field(default=None, exclude_if=is_none)
    """The remote daemon the volume is on, by the ID of this daemon's
    record of it, and so the account of ours it is reached as. Absent,
    the volume is a provider's of this daemon's own. An ID no record has
    is the create's error; the caller must hold the daemons grant's
    `relay` over the record."""
    route: list[DaemonId] = Field(default_factory=list[DaemonId], exclude_if=is_empty)
    """The remote-daemon records the serve is relayed through beyond
    `daemon`, each by its ID on the daemon before it: the volume is on the
    last. Empty, the default, the volume is on `daemon`. Stated only with
    `daemon`: a route with no daemon is the create's error."""
    provider: Identity
    """Which provider holds the volume, by its `(issuer, subject)`. A
    provider the daemon does not accept by that identity is the create's
    error. For a volume on another daemon, a provider of THAT daemon's,
    which this daemon does not check."""
    volume_name: str
    """Which of that provider's volumes, by the name its listing gives
    it. A name the provider holds no volume by is the create's error.
    Naming it takes the `mount` grant over it (see `daemon.grant`); for a
    volume on another daemon, neither is checked here."""
    volume_relative_path: list[str]
    """Where in that volume, as path components from the volume's root;
    empty is the volume itself. A file mount names a regular file, a
    directory mount a directory, and either must exist when the agent is
    created. No component is empty, `.` or `..`."""
    volume_mode: Mode
    """The mode the volume is meant to be in: `persistent`, `ephemeral`
    or `read_only`. The mode is the volume's own, on its provider; this
    states which mode this mount means the volume to have, and a volume
    in another mode refuses the FUSE serve, which is the start's
    error."""
    overlay_disk: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """The most bytes the FUSE serve's own layer may hold, for an
    ephemeral volume: present exactly when `volume_mode` is `ephemeral`,
    absent otherwise, and a mount that has it or lacks it the other way
    round is the create's error. Carried into the `overlay_disk` of the
    `volumes.fuse_serve` the daemon opens for the mount."""
    container_path: list[str]
    """Where the mount appears inside the container, as path components
    from the container's root. No component is empty, `.` or `..`; the
    path is not the root, is no other mount's, and lies inside no other
    mount's, and no other mount's lies inside it."""
