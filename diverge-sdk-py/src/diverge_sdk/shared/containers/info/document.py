"""The image's document, parsed and written."""

from __future__ import annotations

import json as _json
from typing import Annotated, Any, cast

from pydantic import Field, TypeAdapter, ValidationError

from diverge_sdk._model import Strict
from diverge_sdk.shared import canonical
from diverge_sdk.shared.description import Description
from diverge_sdk.shared.error import JsonValue

from .agent import U64, Agent
from .chat import Chat
from .false_or import FalseOr, is_false
from .mode import Mode
from .name import named
from .parse_error import ParseError
from .scope import Scope
from .structured_decisions import StructuredDecisions
from .tool import Tool

__all__ = ["Document", "DOCUMENT", "parse", "render"]

Document = Annotated[Agent | Tool, Field(discriminator="type")]
"""`/.diverge/DIVERGE.md`, parsed: an agent's image's document or a
tool's, told apart by the member `type`, which is `agent` or `tool`.

The frontmatter is one JSON object (raw JSON, which is YAML's flow
style and so reads as a frontmatter anywhere one is expected). Its
member `type` says which of the two it is, and what else it may hold
follows from that. Both have `name`, `description`, `schema`, `memory`,
`disk` and `mode`. An agent's has `chat` and `structured_decisions`
besides, at least one of them an object. A tool's has `scope` besides,
and `frontend` where its program serves one, and `api` where its
program serves one; an agent's has none of the three. No frontmatter
has a member that is none of its type's. The body is the image's
prose, kept as the author left it.

`document.mode` is how an agent or a tool made from the image is kept
running, whichever type it is: the Rust's `Document::mode`.

An image is one of the two and never both. The provider carries and
does not read any of it; a caller reads the type to know what the image
is, the name to call it something, the description to say what it is,
the schema to learn what its program takes, and the rest to learn what
a container of it needs and how it is kept, without knowing the image.

On the wire, and as JSON anywhere, a document is one object: the member
`type`, then its variant's own members."""

DOCUMENT: TypeAdapter[Agent | Tool] = TypeAdapter(Document)


class _AgentFrontmatter(Strict):
    """An agent's frontmatter as written, less its `type`: these members
    and no other."""

    name: str
    description: Description
    schema_: JsonValue = Field(alias="schema")
    memory: U64
    disk: U64
    chat: FalseOr[Chat] = Field(default=False, exclude_if=is_false)
    structured_decisions: FalseOr[StructuredDecisions] = Field(default=False, exclude_if=is_false)
    mode: Mode
    """Required: absent is refused as any missing member is, by the
    model's own error."""


class _CompatibleAgentFrontmatter(_AgentFrontmatter):
    """An agent's frontmatter as a backwards-compatible parse reads it:
    `_AgentFrontmatter` but that `mode` absent is `lazy`, as every agent
    was before an agent's document stated one."""

    mode: Mode = "lazy"


class _ToolFrontmatter(Strict):
    """A tool's frontmatter as written, less its `type`: these members
    and no other."""

    name: str
    description: Description
    schema_: JsonValue = Field(alias="schema")
    memory: U64
    disk: U64
    mode: Mode
    scope: Scope
    frontend: bool = Field(default=False, exclude_if=is_false)
    api: bool = Field(default=False, exclude_if=is_false)
    authorizer: bool = Field(default=False, exclude_if=is_false)


def _is_fence(line: str) -> bool:
    """Whether one line, with the `\\n` that ends it if any, is a fence:
    exactly `---`."""
    return line.removesuffix("\n") == "---"


def _constant(name: str) -> Any:
    raise ValueError(f"`{name}` is not JSON")


def _held(name: str, schema: Any) -> None:
    """Rules 6 and 7 of `parse`: `name` is an image's name, and `schema`
    is an object."""
    if not named(name):
        raise ParseError("name")
    if not isinstance(schema, dict):
        raise ParseError("not_object")


def parse(text: str, backwards_compatible: bool) -> Agent | Tool:
    """Read a `/.diverge/DIVERGE.md` from its text, or raise the
    `ParseError` naming the rule it breaks.

    `backwards_compatible` reads a document by the rules as they were
    when it may have been written, rather than as they are: it is for a
    party that holds documents written before a rule was made stricter
    (a registry, serving the images it already holds) and is `False` for
    every party that takes a document in now. Every rule a release makes
    stricter is relaxed by it, and only by it, as rule 5 states of an
    agent's `mode`.

    The rules, in the order they are checked:

    1. The text begins with a line that is exactly `---`. A line ends at
       `\\n`, so a fence followed by anything else (a space, a carriage
       return) is not one. Otherwise `no_frontmatter`.
    2. The frontmatter is every line after it up to the next line that
       is exactly `---`, which closes it. No such line is
       `unterminated`.
    3. The frontmatter parses as JSON into one object. Otherwise
       `json`.
    4. The object has the member `type`, and its value is the string
       `agent` or the string `tool`. Otherwise `type`.
    5. The object's other members are exactly its type's. Both types
       have `name`, a string; `description`, a `Description`;
       `schema`; `memory` and `disk`, each a whole number of bytes from
       0 to 2 to the power 64 less 1; and `mode`, the string `lazy` or
       the string `eager`; all six required, but that, read
       `backwards_compatible`, an agent's `mode` absent is `lazy`, as
       every agent was before an agent's document stated one. An
       agent's has, besides, perhaps `chat` and perhaps
       `structured_decisions`, each `false` or an object as `FalseOr`
       reads one. A tool's has, besides, `scope`, required, and perhaps
       `frontend` and perhaps `api`, each a boolean. A member of the
       other type's is none of this type's: `chat` or
       `structured_decisions` in a tool's, `scope`, `frontend` or `api`
       in an agent's. A member missing, one that is none of its type's,
       one of the wrong type, or a `description` that is no
       `Description`, is `json`.
    6. `name` is an image's name, as `named` states one. Otherwise
       `name`.
    7. `schema` is an object. Otherwise `not_object`.
    8. In an agent's, at least one of `chat` and `structured_decisions`
       is an object. Otherwise `neither`.
    9. The body is everything after the closing line, as the author
       left it: nothing is trimmed, and a document whose closing line
       is its last has an empty body.

    The text's size is not among them: whoever reads the file out of an
    image holds it to `MAX_BYTES` before this is called."""
    # Lines as the Rust's `split_inclusive` at a newline yields them.
    lines = [piece + "\n" for piece in text.split("\n")]
    lines[-1] = lines[-1][:-1]
    if lines[-1] == "":
        lines.pop()
    if not lines or not _is_fence(lines[0]):
        raise ParseError("no_frontmatter")
    start = len(lines[0])
    end = start
    for line in lines[1:]:
        if _is_fence(line):
            return _of(text[start:end], text[end + len(line) :], backwards_compatible)
        end += len(line)
    raise ParseError("unterminated")


def _of(frontmatter: str, body: str, backwards_compatible: bool) -> Agent | Tool:
    """Rules 3 to 8 of `parse`, over the frontmatter's text, with the
    body it closes over."""
    # Rule 3.
    try:
        members = _json.loads(frontmatter, parse_constant=_constant)
    except ValueError as cause:
        raise ParseError("json", str(cause)) from cause
    if not isinstance(members, dict):
        raise ParseError("json", "not an object")
    members = cast("dict[str, Any]", members)
    # Rule 4.
    kind = members.pop("type", None)
    if not isinstance(kind, str) or kind not in ("agent", "tool"):
        raise ParseError("type")
    rest = _json.dumps(members)
    # Rules 5 to 8.
    if kind == "agent":
        try:
            reader = _CompatibleAgentFrontmatter if backwards_compatible else _AgentFrontmatter
            agent = reader.model_validate_json(rest, strict=True)
        except ValidationError as cause:
            raise ParseError("json", str(cause)) from cause
        _held(agent.name, agent.schema_)
        if agent.chat is False and agent.structured_decisions is False:
            raise ParseError("neither")
        return Agent(
            name=agent.name,
            description=agent.description,
            schema=agent.schema_,
            memory=agent.memory,
            disk=agent.disk,
            chat=agent.chat,
            structured_decisions=agent.structured_decisions,
            mode=agent.mode,
            body=body,
        )
    try:
        tool = _ToolFrontmatter.model_validate_json(rest, strict=True)
    except ValidationError as cause:
        raise ParseError("json", str(cause)) from cause
    _held(tool.name, tool.schema_)
    return Tool(
        name=tool.name,
        description=tool.description,
        schema=tool.schema_,
        memory=tool.memory,
        disk=tool.disk,
        mode=tool.mode,
        scope=tool.scope,
        frontend=tool.frontend,
        api=tool.api,
        authorizer=tool.authorizer,
        body=body,
    )


def _pretty(value: Any, indent: str, out: list[str]) -> None:
    """`value` as serde_json's pretty printer writes it: two spaces a
    level, `": "` between a key and its value, an empty object or array
    as `{}` or `[]`, floats as `canonical` writes them."""
    if isinstance(value, dict) and value:
        inner = indent + "  "
        out.append("{\n")
        for index, (key, item) in enumerate(value.items()):  # pyright: ignore[reportUnknownVariableType, reportUnknownMemberType, reportUnknownArgumentType]
            if index:
                out.append(",\n")
            out.append(inner + _json.dumps(key, ensure_ascii=False) + ": ")
            _pretty(item, inner, out)
        out.append("\n" + indent + "}")
    elif isinstance(value, list) and value:
        inner = indent + "  "
        out.append("[\n")
        for index, item in enumerate(value):  # pyright: ignore[reportUnknownVariableType, reportUnknownArgumentType]
            if index:
                out.append(",\n")
            out.append(inner)
            _pretty(item, inner, out)
        out.append("\n" + indent + "]")
    else:
        out.append(canonical.bytes(value).decode("utf-8"))


def render(document: Agent | Tool) -> str:
    """Write the document back as its text: `---`, the frontmatter
    (`type` first, then the name, the description, the schema, the
    memory, the disk, in a tool's `mode` and `scope`, and its `frontend`
    and `api`, each when it is `true`, and, in an agent's, `chat` and
    `structured_decisions` when they are not `false`, then `mode`)
    pretty-printed,
    `---`, and the body, each fence on a line of its own. `parse` of
    what it writes is this document again, member for member: a
    pretty-printed object has no line that is exactly `---`, and the
    body is copied verbatim."""
    members = document.model_dump(mode="json", by_alias=True)
    del members["body"]
    out: list[str] = []
    _pretty(members, "", out)
    return f"---\n{''.join(out)}\n---\n{document.body}"
