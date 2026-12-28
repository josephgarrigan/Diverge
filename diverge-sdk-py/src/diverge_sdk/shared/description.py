"""One short line of plain text: an image's description."""

from __future__ import annotations

import unicodedata
from typing import Annotated, Literal

from pydantic import AfterValidator, StrictStr

__all__ = ["DESCRIPTION_CHARACTERS", "Description", "DescriptionError", "DescriptionErrorKind", "check", "new"]

DESCRIPTION_CHARACTERS = 132
"""The most characters a `Description` holds: the limit, and the
plain-text rule with it, of the `description` of a Chrome extension's
manifest ("no more than 132 characters")."""

DescriptionErrorKind = Literal["empty", "long", "control", "untrimmed"]
"""Which rule a string broke."""


class DescriptionError(ValueError):
    """The rule a string broke: no characters; more than
    `DESCRIPTION_CHARACTERS`, with how many; a control character; or
    whitespace at the start or the end."""

    kind: DescriptionErrorKind
    """Which."""
    characters: int | None
    """How many characters, for `long`."""

    def __init__(self, kind: DescriptionErrorKind, characters: int | None = None) -> None:
        super().__init__(
            "a description is empty"
            if kind == "empty"
            else f"a description is {characters} characters, more than {DESCRIPTION_CHARACTERS}"
            if kind == "long"
            else "a description holds a control character"
            if kind == "control"
            else "a description starts or ends with whitespace"
        )
        self.kind = kind
        self.characters = characters


def check(text: str) -> DescriptionError | None:
    """Which rule `text` breaks, or `None` when it is a description.
    Checked in the Rust's order; characters are Unicode scalar values."""
    characters = len(text)
    if characters == 0:
        return DescriptionError("empty")
    if characters > DESCRIPTION_CHARACTERS:
        return DescriptionError("long", characters)
    if any(unicodedata.category(character) == "Cc" for character in text):
        return DescriptionError("control")
    if text.strip() != text:
        return DescriptionError("untrimmed")
    return None


def new(text: str) -> str:
    """`text` as a description, or the `DescriptionError` it breaks."""
    error = check(text)
    if error is not None:
        raise error
    return text


Description = Annotated[StrictStr, AfterValidator(new)]
"""One short line of plain text: what an image's description is made
of. The rules:

1. **Plain text.** One line: no control character (no newline, no
   tab) anywhere in it.
2. **Short.** At least one character, and at most
   `DESCRIPTION_CHARACTERS`, counted as Unicode scalar values.
3. **Trimmed.** No whitespace at its start or its end, so that two
   descriptions that read the same are the same.

A string that breaks a rule is no description: it does not validate,
and on the wire it is malformed."""
