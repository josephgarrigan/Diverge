"""One tool template: what an agent's program declares as a dependency,
and what a civilization makes a tool from."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_empty
from diverge_sdk.civilization.expose.expose import Expose
from diverge_sdk.shared import canonical
from diverge_sdk.shared.error import JsonValue

from ..request.image import Image

__all__ = ["Template", "id"]

U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class Template(Model):
    """One tool container, as a template: everything the caller needs to
    deploy it that the tool's image does not say for itself, as fields
    and not as words. An agent's program declares one for each tool it
    depends on, and it is the civilization's tool template (what a
    `tools.templates.create` makes and an agent's record lists by id):
    one shape and one id either way. A tool container depends on nothing.

    A `Container` is an image, two limits and arguments. The
    image and the arguments are here, member for member. The limits are
    the image's own (the `memory` and the `disk` of its document) and
    what this adds to each.

    **What the image says, and this does not.** The image is a tool's:
    its document's `type` is `tool`. A declaration of an agent's image is
    the registration's error, and a listing of one on an agent's record
    is the attach's. That document, and not this, says how the tool is kept
    running (its `mode`), how far it is shared (its `scope`), and the
    memory and the disk it needs. So two agents that have a tool of one
    image have one kind of tool, and no template says of an image what
    the image does not.

    **Where it runs.** A template names no provider: the caller chooses
    one at each start.

    What the tool may ask of the caller is not here: the tool's own
    program declares it at its registration, every time it starts. There
    are no instructions and no name. A template is named by its ID: the
    lowercase hexadecimal SHA-256 of its canonical bytes (this template
    as compact JSON, absent members omitted, the image's `references`
    absent too, every object key sorted at every depth, the `arguments`
    included), sixty-four characters, computed over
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
    the attach's."""
    extra_disk: U64
    """The bytes the tool container may write beyond what its image
    says it needs, summed with the image's own `disk` as `extra_memory`
    is."""
    arguments: JsonValue
    """The arguments the tool container is registered with: the
    `arguments` of the run request that makes it, verbatim."""
    expose: list[Expose] = Field(default_factory=list[Expose], exclude_if=is_empty)
    """What of the tool is reached at a public URL. Of an image of any
    mode and scope, though one whose scope is `instance` has no `path`
    named. Open for as long as the tool is there to expose.
    Absent when empty."""

    def hashed(self) -> Template:
        """The template as its id hashes it: the same, with the image's
        references absent, since where the bytes may be fetched is not
        what the tool is."""
        return self.model_copy(update={"image": self.image.hashed()})


def id(template: Template) -> str:  # noqa: A001
    """The template's id: the lowercase hexadecimal SHA-256 of
    `template.hashed()`'s canonical bytes."""
    return canonical.sha256(template.hashed())
