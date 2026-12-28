"""A generation: a number, written in decimal."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import AfterValidator, StrictStr

__all__ = ["Generation", "GenerationError", "GenerationErrorKind", "new", "next", "compare", "from_int"]

GenerationErrorKind = Literal["empty", "not_digits"]
"""Which rule a string broke."""


class GenerationError(ValueError):
    """The rule a string broke: no characters; or a character that is
    not an ASCII digit."""

    kind: GenerationErrorKind
    """Which."""

    def __init__(self, kind: GenerationErrorKind) -> None:
        super().__init__(
            "a generation is at least one digit"
            if kind == "empty"
            else "a generation is ASCII digits and nothing else"
        )
        self.kind = kind


def new(digits: str) -> str:
    """`digits` as a generation, kept without the zeros in front (rule
    2), or the `GenerationError` saying which rule it breaks."""
    if not digits:
        raise GenerationError("empty")
    if not (digits.isascii() and digits.isdigit()):
        raise GenerationError("not_digits")
    return digits.lstrip("0") or "0"


Generation = Annotated[StrictStr, AfterValidator(new)]
"""A generation: a number with no greatest value, written in decimal.
The rules:

1. **Digits, and nothing else.** One or more of the ASCII digits `0`
   through `9`: no sign, no space, no separator. However many: there is
   no longest.
2. **Its value is the number the digits write.** Zeros in front add
   nothing: `007` is `7`, and is kept as `7`.
3. **Compared by value**, whatever their lengths: `10` is greater than
   `9`. `compare` says which of two is the greater; as strings they do
   not sort by value.
4. **A string, on the wire.** A JSON number is read by most as a float
   or a fixed width, and a generation fits in neither.

A string that breaks rule 1 is no generation: it does not validate, and
a request that carries it is malformed."""


def next(generation: Generation) -> Generation:
    """The generation one greater than this. Worked on the digits, so no
    generation is too long for it. Raises the `GenerationError` for a
    string that is no generation."""
    digits = new(generation)
    # The nines at the end turn to zeros, and the digit before them is
    # one more.
    kept = digits.rstrip("9")
    zeros = "0" * (len(digits) - len(kept))
    if not kept:
        # Every digit was a nine.
        return "1" + zeros
    return kept[:-1] + chr(ord(kept[-1]) + 1) + zeros


def compare(a: Generation, b: Generation) -> int:
    """Rule 3: how `a` stands to `b` by value: negative where it is the
    lesser, zero where they are the same number, positive where it is
    the greater. With no zeros in front, the longer is the greater, and
    of two as long the one that sorts later: nothing is read into a
    number, so no generation is too long to compare. Raises the
    `GenerationError` for a string that is no generation."""
    left, right = new(a), new(b)
    if len(left) != len(right):
        return -1 if len(left) < len(right) else 1
    return (left > right) - (left < right)


def from_int(value: int) -> Generation:
    """A count is a generation: what a clock reads, for one. The Rust's
    `From<u128>`. One below zero is no count, and is the
    `GenerationError`."""
    return new(str(value))
