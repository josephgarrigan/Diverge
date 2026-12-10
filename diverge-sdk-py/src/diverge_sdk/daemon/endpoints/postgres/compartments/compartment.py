"""One compartment, as a request names it and the daemon answers it."""

from __future__ import annotations

import hashlib
from typing import Annotated, Literal

from pydantic import BaseModel, Field, TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.container_proxy.inside.postgres import Scope
from diverge_sdk.daemon.endpoints.postgres.container import Container
from diverge_sdk.shared import canonical

__all__ = [
    "Compartment",
    "COMPARTMENT",
    "Instance",
    "Template",
    "TemplateVariant",
    "Image",
    "ImageVariant",
    "Kind",
    "Scope",
]

Kind = Literal["agent", "standalone_tool", "dependency_tool"]
"""What kind of container a compartment is of: the family of the
container that first reached it. Snake case on the wire: `"agent"`,
`"standalone_tool"`, `"dependency_tool"`. It is not the `type` of an
image's document, which is `agent` or `tool`: an `image` compartment
of a tool's image is one compartment, whichever of the two tool
families reached it first, and both reach it."""


class Instance(Strict):
    """One container's own: see `Container`. A dependency tool's owner is
    an agent, never `"template"`: a template-scoped tool has none."""

    instance: Container

    def name(self) -> str:
        """The compartment's name in Postgres, its database's and its owner
        role's: `d`, then the first sixteen bytes of the SHA-256 of
        its canonical bytes as one 128-bit number in base 36, to
        twenty-five digits. The Rust's `Compartment::name`."""
        return _name(self)

    def scope(self) -> Scope:
        """Which of a container's three scopes this is."""
        return "instance"


class Template(Model):
    """The members of a `template` compartment."""

    kind: Kind
    """What the template makes: see `Kind`."""
    template: str
    """The template, by id."""


class TemplateVariant(Strict):
    """Every container's made from one template."""

    template: Template

    def name(self) -> str:
        """The compartment's name in Postgres, its database's and its owner
        role's: `d`, then the first sixteen bytes of the SHA-256 of
        its canonical bytes as one 128-bit number in base 36, to
        twenty-five digits. The Rust's `Compartment::name`."""
        return _name(self)

    def scope(self) -> Scope:
        """Which of a container's three scopes this is."""
        return "template"


class Image(Model):
    """The members of an `image` compartment."""

    digest: str
    """The image, by digest."""


class ImageVariant(Strict):
    """Every container's of one image."""

    image: Image

    def name(self) -> str:
        """The compartment's name in Postgres, its database's and its owner
        role's: `d`, then the first sixteen bytes of the SHA-256 of
        its canonical bytes as one 128-bit number in base 36, to
        twenty-five digits. The Rust's `Compartment::name`."""
        return _name(self)

    def scope(self) -> Scope:
        """Which of a container's three scopes this is."""
        return "image"


Compartment = Annotated[Instance | TemplateVariant | ImageVariant, Field(union_mode="left_to_right")]
"""One compartment: what a container's connection reaches on the
listener of its scope, `instance`, `template` or `image`. Externally
tagged on the wire, snake case, the member naming which of
the three it is:

- `{"instance":{"agent":{...}}}`, `{"instance":{"tool":{...}}}` or
  `{"instance":{"dependency":{"template":...,"owner":{"agent":{...}}}}}`:
  one container's own, see `Container`.
- `{"template":{"kind":...,"template":...}}`: every container's made
  from one template, the template by id.
- `{"image":{"digest":...}}`: every container's of one image, the image
  by digest.

# Whose each is

| container | `instance` | `template` | `image` |
|---|---|---|---|
| an agent | the agent | its agent template | its image |
| a standalone tool | the tool | its tool template | its image |
| a dependency tool, scope `instance` | the agent and the dependency template | the dependency template | its image |
| a dependency tool, scope `template` | none: the connection is refused | the dependency template | its image |

A request names an agent either way, by name or by template and index;
the daemon answers the form that always names, template and index. A
filter and a grant match the answered form alone. Each variant's
`scope()` says which of a container's three scopes it is, and its
`name()` is its name in Postgres."""

COMPARTMENT: TypeAdapter[Instance | TemplateVariant | ImageVariant] = TypeAdapter(Compartment)

_BASE36 = "0123456789abcdefghijklmnopqrstuvwxyz"
"""The digits of base 36, in order of their value."""

_BASE36_WIDTH = 25
"""How many base-36 digits a 128-bit number takes at most: 36 to the
25th exceeds 2 to the 128th, and 36 to the 24th does not."""


def _name(compartment: BaseModel) -> str:
    """The compartment's name in Postgres: its database's, and its owner
    role's. `d`, then the first sixteen bytes of the SHA-256 of the
    compartment's canonical bytes (`shared.canonical.bytes`), an agent in
    it by its template and index, as one 128-bit number written in base
    36, `0`-`9` then `a`-`z`, to twenty-five digits, zeros leading.
    Twenty-six bytes of `[a-z0-9]`: stable, safe to write as a bare
    identifier (the `d` makes it begin with a letter, which an unquoted
    name must and a base-36 number may not) and short enough that `_`
    and a role's name of up to `ROLE_MAX_LEN` bytes still fit Postgres's
    sixty-three. The daemon
    names the compartment by it, and a container computes it from what it
    was registered with, see `container_proxy.inside.role_name`."""
    value = int.from_bytes(hashlib.sha256(canonical.bytes(compartment)).digest()[:16], "big")
    digits: list[str] = []
    for _ in range(_BASE36_WIDTH):
        value, digit = divmod(value, 36)
        digits.append(_BASE36[digit])
    return "d" + "".join(reversed(digits))
