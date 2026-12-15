"""Every tool template, the templates of the tools the agent that asks
has, the templates listed, or only these."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk.shared.permission.tags import Tags

from .listed import Listed

__all__ = ["Within", "WITHIN"]

Within = Annotated[Literal["any", "attached"] | Listed | Tags, Field(union_mode="left_to_right")]
"""How far a grant over tool templates reaches: every tool template
there is, the templates of the tools the agent holding the grant has,
the templates listed, or only those the `Tags` let through. Flat on the
wire: the string `"any"`, the string `"attached"`, the object
`{"ids":[...]}`, or the tags object as it is. No word is an object, and
neither object decodes as the other, so the four shapes never collide; a
string that is neither word does not decode.

# `attached` is the templates of the tools the agent has

A word no grant of the daemon's own has: it names nothing and reaches
the tool templates on the other side from the container that holds the
grant. The rules:

1. **The template of every tool the agent has.** Held by an agent's
   container, it reaches the template each tool the agent has is made
   from, whether or not that tool is running, judged at every request.
   The tools an agent has are those `tools.Within` states: those whose
   templates its latest registration declared, and those its record
   lists.
2. **This daemon's tools only.** A tool another daemon runs has no
   template here, and the word reaches none for it.
3. **Held by a tool's container**, it reaches nothing: agents have
   tools, and no tool has one. The agent templates have the same word
   the other way: see `agents_templates.Within`.
4. **Every action, and tagging.** It is a reach as any is: of an `Over`
   grant, of an `Attach` grant and of a tagging grant alike.
5. **No template of its own.** A container's own template is not
   reached by the word, and there is no `self` over templates.

# `{"ids":[...]}` is exactly the templates listed

The kind's own `Listed`: each a template by its id. It reaches those
templates and no other, whatever their tags; one that does not exist, or
no longer does, is reached by nothing. An empty list reaches nothing.

The shapes are tried in order, as serde tries them: a word, then the
list (the kind's own `Listed`), then the tags. The list requires its one
member and the tags refuse it, so an object is one or the other and
never both."""

WITHIN: TypeAdapter[Literal["any", "attached"] | Listed | Tags] = TypeAdapter(Within)
