"""The members an agent's create names beside its name."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.daemon.endpoints.agents.create.client.request.fuse_mount import FuseMount
from diverge_sdk.daemon.endpoints.agents.create.client.request.volume_mount import VolumeMount
from diverge_sdk.shared.identity import Identity

__all__ = ["Inner"]


class Inner(Model):
    """Everything a create names beside the name: the template, and what
    the container has beyond its template (a provider where the template
    names none, volume mounts on the provider in effect, and FUSE
    mounts). No account is among them: no container holds one. Flattened
    into an agent's create, so its members are the request's own: the
    request extends this.

    Beside the template's, never in its place:

    - The provider in effect is the template's where it names one, this
      one's where the template names none, and otherwise none: the daemon
      chooses a provider at each start.
    - The mounts in effect are the template's, in order, and these after
      them, list by list.
    - A `provider` here, the template naming one, is the create's error.
    - A `volume_mounts` entry here, with no provider in effect, is the
      create's error."""

    template: str
    """The template the container is made from, by its id: the hash an
    agents `templates.create` answered. An id no agent template of the
    caller's has is the create's error. Everything the template says is
    the container's for its life."""
    provider: Identity | None = Field(default=None, exclude_if=is_none)
    """The one provider the container runs on, where its template names
    none, by its identity as the daemon knows it. Absent, and the
    template naming none, the container runs on whichever provider the
    daemon chooses, and mounts no volume."""
    volume_mounts: list[VolumeMount] = Field(default_factory=list[VolumeMount], exclude_if=is_empty)
    """Volumes of the provider in effect, made visible inside the
    container, after the template's own, in order. With no provider in
    effect, an entry is the create's error."""
    fuse_file_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """Files of providers' volumes served LIVE across the daemon, mounted
    one each over FUSE, after the template's own. Overwritten in place
    only; a program that replaces its file by rename needs a directory
    mount."""
    fuse_directory_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """Directories of providers' volumes served LIVE across the daemon,
    mounted one each over FUSE, after the template's own. No other mount
    may lie inside one."""
