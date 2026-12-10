"""An agent's image's document."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field

from diverge_sdk._model import Strict
from diverge_sdk.shared.description import Description
from diverge_sdk.shared.error import JsonValue

from .chat import Chat
from .false_or import FalseOr, is_false
from .mode import Mode
from .structured_decisions import StructuredDecisions

__all__ = ["Agent"]

U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class Agent(Strict):
    """The document of an image whose program is an agent: its `type`
    is `agent`. What every image says of itself (its name, what it is,
    what it takes, what it needs) and how the agent's program chats and
    makes structured decisions, and how a container of it is kept
    running: its `Mode`. It has no `scope`: that is a tool's.

    An agent does at least one of the two: at least one of `chat` and
    `structured_decisions` is an object. `parse` refuses a frontmatter
    in which both are `false` or absent."""

    type: Literal["agent"] = "agent"
    name: str
    """The image's own name, as its author states it: what a repository
    may be named, but that it may have capitals, which `named` states
    and `parse` holds it to. Nothing makes it unique: two images may say
    the same name, and the digest is still what an image is."""
    description: Description
    """What the image is, in one line, as its author states it: a
    `Description`. The one description an image has: it is the image's
    own, and no party keeps another beside the image."""
    schema_: JsonValue = Field(alias="schema")
    """The JSON Schema of the image's arguments, as the frontmatter
    states it: a JSON object, since a schema is one and `parse` refuses
    anything else. A JSON value rather than a typed schema, because a
    schema is a document in its own vocabulary."""
    memory: U64
    """The memory the image's program needs, in BYTES: what a container
    of the image has before anyone gives it more. A container's limit is
    this and what its template adds (`extra_memory`), summed."""
    disk: U64
    """The bytes the image's program needs to WRITE, in BYTES: its
    container's own filesystem, over the image it came from, before
    anyone gives it more. A container's limit is this and its template's
    `extra_disk`, summed. The image's layers are not counted, and no
    mount is."""
    chat: FalseOr[Chat] = Field(default=False, exclude_if=is_false)
    """Whether the program chats (takes a message and answers it) and
    how: `False`, or a `Chat`. Never `True`. Absent, `False`."""
    structured_decisions: FalseOr[StructuredDecisions] = Field(default=False, exclude_if=is_false)
    """Whether the program makes structured decisions, and how: `False`,
    or a `StructuredDecisions`. Never `True`. Absent, `False`."""
    mode: Mode
    """How a container of the image is kept running: `lazy`, run while
    something holds it, or `eager`, kept running for as long as the
    agent is. See `Mode`. Required."""
    body: str
    """Everything after the closing `---` line, verbatim: leading blank
    lines, trailing newline and all."""
