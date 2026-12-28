"""One question's answer."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, StrictFloat, TypeAdapter

from diverge_sdk._model import Strict

__all__ = ["Answer", "ANSWER", "Noul", "Choice", "Score"]

Number = StrictFloat
"""A JSON number, never a string, held as a float: what a Rust
`Decimal` reads and writes as (`serde-float`), so that `1` is written
back as `1.0`, as the Rust writes it."""


class Noul(Strict):
    """A noul's answer: the one number."""

    noul: Number
    """The number."""


class Choice(Strict):
    """A choice's answer: a probability for each option, by the
    option's value."""

    probabilities: dict[str, Number]
    """Each option's probability, keyed by its value, in the order the
    agent's program stated them."""


class Score(Strict):
    """A score's answer: a probability for each level. No score: a
    `score` member is unknown, and an answer that states one is not an
    answer."""

    probabilities: list[Number]
    """Each level's probability, in the levels' order."""


Answer = Annotated[Score | Choice | Noul, Field(union_mode="left_to_right")]
"""The answer to one `Question`, of the kind the question is.
Untagged: the three shapes share no set of members, and each takes no
member but its own, so a value is exactly one of them, tried in the
Rust's order.

| question | answer |
|---|---|
| noul | `{"noul": 0.25}` |
| choice | `{"probabilities": {"<option value>": 0.7, ...}}` |
| score | `{"probabilities": [0.1, 0.2, ...]}` |

Probabilities, and nothing made of them: an agent's program names no
winning option and states no score. Both are the civilization's to compute
when it keeps the answer in the agent's log. Every number is a JSON
number, never a string."""

ANSWER: TypeAdapter[Score | Choice | Noul] = TypeAdapter(Answer)
