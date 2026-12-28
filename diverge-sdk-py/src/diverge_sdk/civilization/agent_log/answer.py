"""One question's answer, as the log keeps it."""

from __future__ import annotations

from decimal import Decimal
from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.structured_decisions import answer as said_answer
from diverge_sdk.shared.containers.structured_decisions.answer import Noul, Number

__all__ = ["Answer", "ANSWER", "Choice", "Score", "of"]


class Choice(Strict):
    """A choice's answer, kept: the winning option, and the
    probabilities it won by."""

    choice: str
    """The option that won, by its value: rule 1 of `of`."""
    probabilities: dict[str, Number]
    """Each option's probability, keyed by its value, in the order the
    agent's program stated them."""


class Score(Strict):
    """A score's answer, kept: the score, and the probabilities it is
    the sum of."""

    score: Number
    """The score: rule 2 of `of`."""
    probabilities: list[Number]
    """Each level's probability, in the levels' order."""


Answer = Annotated[Score | Choice | Noul, Field(union_mode="left_to_right")]
"""The answer to one question as the agent's log keeps it: what the
agent's program said (see `structured_decisions.Answer`) and what the
civilization made of it. Untagged, each shape taking no member but its own.

| question | answer |
|---|---|
| noul | `{"noul": 0.25}` |
| choice | `{"choice": "<option value>", "probabilities": {"<option value>": 0.7, ...}}` |
| score | `{"score": 1.7, "probabilities": [0.1, 0.2, ...]}` |

The `choice` and the `score` are never the program's: the civilization
computes both as it writes the item, by the rules `of` states."""

ANSWER: TypeAdapter[Score | Choice | Noul] = TypeAdapter(Answer)

_MAX = Decimal("79228162514264337593543950335")
"""The largest a Rust `Decimal` holds; the smallest is its negation."""


def _saturate(value: Decimal) -> Decimal:
    return max(-_MAX, min(_MAX, value))


def of(said: said_answer.Score | said_answer.Choice | Noul) -> Score | Choice | Noul:
    """The answer the log keeps for `said`, an answer of the agent's
    program. The Rust's `Answer::of`. The rules:

    1. **A choice's `choice` is the key with the highest probability.**
       Where several keys share the highest, the one that sorts first as
       text, byte by byte. With no probabilities at all it is the empty
       string.
    2. **A score's `score` is the sum, over its probabilities, of each
       probability times its position**, the first counting `0`. With no
       probabilities it is `0`.
    3. **Nothing is checked** against the question.
    4. **Nothing fails.** A product or a sum too large for a decimal is
       the largest, or the smallest, a decimal holds.
    5. **A noul is kept as said.**"""
    if isinstance(said, said_answer.Choice):
        won: tuple[str, float] | None = None
        for value, probability in said.probabilities.items():
            if (
                won is None
                or probability > won[1]
                or (probability == won[1] and value.encode("utf-8") < won[0].encode("utf-8"))
            ):
                won = (value, probability)
        return Choice(choice="" if won is None else won[0], probabilities=dict(said.probabilities))
    if isinstance(said, said_answer.Score):
        total = Decimal(0)
        for level, probability in enumerate(said.probabilities):
            total = _saturate(total + _saturate(Decimal(repr(probability)) * level))
        return Score(score=float(total), probabilities=list(said.probabilities))
    return said
