"""One tool template: what an agent's program declares as a dependency,
and what a daemon makes a tool from."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.daemon.endpoints.agents.create.client.request.fuse_mount import FuseMount
from diverge_sdk.daemon.endpoints.agents.create.client.request.provider import Provider
from diverge_sdk.daemon.expose.expose import Expose
from diverge_sdk.shared import canonical
from diverge_sdk.shared.error import JsonValue

from ..request.image import Image
from .mount import Mount

__all__ = ["Template", "id"]

U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class Template(Model):
    """One tool container, as a template: everything the caller needs to
    deploy it that the tool's image does not say for itself, as fields
    and not as words. An agent's program declares one for each tool it
    depends on, and it is the daemon's tool template (what a
    `tools.templates.create` makes and an agent's record lists by id):
    one shape and one id either way. A tool container depends on nothing.

    A `Container` is an image, two limits, mounts and arguments. The
    image and the arguments are here, member for member. The limits are
    the image's own (the `memory` and the `disk` of its document) and
    what this adds to each. The mounts are of two kinds, and a template
    may name both:

    1. **The caller's volumes.** A `provider` the tool runs on with the
       volumes of it the tool mounts, and files and directories of
       providers' volumes served live over FUSE (`fuse_file_mounts` and
       `fuse_directory_mounts`).
    2. **The agent's own files and directories.**
       `agent_fuse_file_mounts` and `agent_fuse_directory_mounts`, each
       a path in the agent container served live at a path in the tool
       container.

    **What the image says, and this does not.** The image is a tool's:
    its document's `type` is `tool`. A declaration of an agent's image is
    the registration's error, and a listing of one on an agent's record
    is the edit's. That document, and not this, says how the tool is kept
    running (its `mode`), how far it is shared (its `scope`), and the
    memory and the disk it needs. So two agents that have a tool of one
    image have one kind of tool, and no template says of an image what
    the image does not.

    **The agent's mounts are a lazy tool's of one agent.** An agent mount
    is a path of the agent the tool is for, so there must be one agent
    whose path it is, and that agent's run must be the tool's: only a
    template of an image whose `mode` is `lazy` and whose `scope` is
    `instance` names any. A template that names an agent mount of an
    image of any other mode or scope is refused where an agent comes to
    have it: the registration's error, where it is declared, and the
    edit's, where it is listed.

    **The volumes are any tool's.** A provider and a volume mount are
    named of an image of any mode and any scope. The rules, each the
    error of what makes the template (a create, or a registration that
    declares it) where it is not kept:

    1. **A provider only with volume mounts.** A `provider` with no
       volume mount is refused. A tool that names a provider runs on it
       and on no other; a tool that names none runs where the caller
       chooses.
    2. **What is named exists.** The provider, and the provider of every
       FUSE mount, is one the caller knows; every volume named is one
       its provider lists when the template is made; every volume is
       served as the mount asks; and a mount of a volume on another
       daemon names a record the caller has.
    3. **A declaration asks no permission.** Naming a volume in a
       declaration takes no `mount` over it, and naming another daemon's
       takes no `relay` over its record: a declaration is the image's,
       and is deployed as declared. A create is a caller's, and takes
       both.
    4. **Held while the template is there.** A volume, a provider and
       another daemon's record that the template names are in use for as
       long as the template is on record, whether or not a tool is made
       from it, and none is deleted until the template is.

    What the tool may ask of the caller is not here: the tool's own
    program declares it at its registration, every time it starts. There
    are no instructions and no name. A template is named by its ID: the
    lowercase hexadecimal SHA-256 of its canonical bytes (this template
    as compact JSON, absent members omitted, the image's `references`
    absent too, every object key sorted at every depth, the `arguments`
    and the mounts included), sixty-four characters, computed over
    `hashed`: see `id`. Two declarations with one id are one dependency,
    and a list that declares one twice is refused; the same template
    under the same owner (the one agent, for an image whose `scope` is
    `instance`, or nobody in particular, for one whose `scope` is
    `template`) is the same tool, whichever way an agent has it. The
    caller merges the tool's MCP tools into an agent's list under the
    name the tool's own server gives itself, and the program knows which
    tool serves each by the keys under `_meta`: see `shared.mcp`."""

    image: Image
    """The image: a digest and its references, as a
    `containers::tools::run` request names one. A tool's."""
    extra_memory: U64
    """The memory the tool container has beyond what its image says it
    needs, in bytes. `0` gives it what the image needs and no more. A
    sum with the image's own past 2 to the power 64 less 1 is refused
    where an agent comes to have the tool: the registration's error, or
    the edit's."""
    extra_disk: U64
    """The bytes the tool container may write beyond what its image
    says it needs, summed with the image's own `disk` as `extra_memory`
    is."""
    arguments: JsonValue
    """The arguments the tool container is registered with: the
    `arguments` of the run request that makes it, verbatim."""
    provider: Provider | None = Field(default=None, exclude_if=is_none)
    """The one provider the tool container runs on, and the volumes of
    that provider it mounts: see `Provider`. Named only with at least
    one volume mount. Absent, the caller chooses a provider at each
    start, and the tool mounts no volume of one directly."""
    fuse_file_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """Files of providers' volumes served live across the caller,
    mounted one each over FUSE into the tool container. Absent when
    empty."""
    fuse_directory_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """Directories of providers' volumes served live across the caller,
    mounted one each over FUSE into the tool container. Absent when
    empty."""
    agent_fuse_file_mounts: list[Mount] = Field(default_factory=list[Mount], exclude_if=is_empty)
    """Files of the agent container served live into the tool
    container, one each over FUSE: see `Mount`. Only of an image whose
    `mode` is `lazy` and whose `scope` is `instance`. Absent when
    empty."""
    agent_fuse_directory_mounts: list[Mount] = Field(default_factory=list[Mount], exclude_if=is_empty)
    """Directories of the agent container served live into the tool
    container, one each over FUSE: see `Mount`. Only of an image whose
    `mode` is `lazy` and whose `scope` is `instance`. Absent when
    empty."""
    expose: list[Expose] = Field(default_factory=list[Expose], exclude_if=is_empty)
    """What of the tool is reached at a public URL. Of an image of any
    mode and scope. Open for as long as the tool is there to expose.
    Absent when empty."""

    def hashed(self) -> Template:
        """The template as its id hashes it: the same, with the image's
        references absent, since where the bytes may be fetched is not
        what the tool is."""
        return self.model_copy(update={"image": self.image.hashed()})

    def agent_mounts(self) -> bool:
        """Whether the template names any mount of the agent's files or
        directories: what only a lazy tool of one agent may."""
        return bool(self.agent_fuse_file_mounts or self.agent_fuse_directory_mounts)


def id(template: Template) -> str:  # noqa: A001
    """The template's id: the lowercase hexadecimal SHA-256 of
    `template.hashed()`'s canonical bytes."""
    return canonical.sha256(template.hashed())
