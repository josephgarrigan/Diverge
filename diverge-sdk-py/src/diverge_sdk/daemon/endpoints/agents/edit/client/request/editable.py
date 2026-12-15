"""The agent as a patch sees it."""

from __future__ import annotations

from typing import Annotated

from pydantic import AfterValidator, Field

from diverge_sdk._model import Strict, by_key
from diverge_sdk.daemon.endpoints.agents.create.client.request.fuse_mount import FuseMount
from diverge_sdk.daemon.endpoints.agents.create.client.request.volume_mount import VolumeMount
from diverge_sdk.shared.identity import Identity

from .listing import Listing

__all__ = ["Editable"]


class Editable(Strict):
    """The members of an agent an edit may change, as one JSON document:
    what a patch is applied to, and what its result must be again: every
    member present, a member the patch takes away read as absent or empty,
    and no member this type does not have.

    The agent's own, and nothing of its template: every member here is what
    the agent's create named beside its template, as `daemon.create.Inner`
    states it. The template's provider and the template's mounts are not
    in this document, and no patch reaches them: an edit adds to what the
    template says, and takes away only what the agent added.

    # The tools

    `tools` is the one member a create does not name: an agent is made
    with none, and given them by an edit. It is an object, keyed by tool
    template, so that one tool is added by one `add` and taken by one
    `remove`, each naming its own key and reading nothing of the rest:
    `{"op":"add","path":"/tools/<id>","value":{}}`,
    `{"op":"remove","path":"/tools/<id>"}`. It is the one member that
    changes while the agent's container runs, whatever the agent is
    doing: see `agents.edit` for how each change is made.

    # What is not here

    The template, the index, who made the agent and when: none of them
    changes after the create. Nor is what the agent's program declares:
    the tools it has as dependencies are its registration's to say."""

    name: str | None = None
    """The name, unique among the caller's agents; another's is the edit's
    `in_use`. `None`, the agent has no name, and is reached once and for
    all only."""
    provider: Identity | None = None
    """The agent's own provider, where its template names none. `None`, it
    has none, and the daemon chooses a provider at each start. A result
    that names one, the template naming one, is the edit's error. A result
    whose provider differs, the agent's container running, is answered
    `active`."""
    volume_mounts: list[VolumeMount] = Field(default_factory=list[VolumeMount])
    """Volumes of the provider in effect (the template's, or this
    document's) as the agent is to mount them after its template's own: see
    `VolumeMount`. Ordered, and applied in order; no mount's path, in any
    list, is a prefix of another's. With no provider in effect, an entry
    is the edit's error; so is one naming a volume the provider in effect
    does not list."""
    fuse_file_mounts: list[FuseMount] = Field(default_factory=list[FuseMount])
    """Files of providers' volumes served live across the daemon, mounted
    one each over FUSE after the template's own: see `FuseMount`."""
    fuse_directory_mounts: list[FuseMount] = Field(default_factory=list[FuseMount])
    """Directories of providers' volumes served live across the daemon,
    mounted one each over FUSE after the template's own: see
    `FuseMount`."""
    tools: Annotated[dict[str, Listing], AfterValidator(by_key)] = Field(default_factory=dict[str, Listing])
    """The tools the agent's record lists, each keyed by the id of the
    tool template it is made from, its value where it runs: `{}` for a
    tool of this daemon, or another daemon. See `Listing`. One tool to a
    template: the same template is not listed here and on another daemon
    at once, or on two. Written with its keys sorted, as the Rust's map
    is."""
