"""A remote civilization's record, by what it reaches and as whom."""

from __future__ import annotations

import hashlib
from typing import Annotated, Literal

from pydantic import AfterValidator

from diverge_sdk.shared import canonical
from diverge_sdk.shared.identity import Identity

__all__ = ["CivilizationId", "CivilizationIdError", "CivilizationIdErrorKind", "parse", "to_string", "of"]

_ALPHABET = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
_DIGITS = 11
"""The most digits a 64-bit value takes in base62."""

CivilizationIdErrorKind = Literal["empty", "long", "digit", "leading_zero", "overflow"]


class CivilizationIdError(ValueError):
    """A string that is no civilization ID: no characters; more than eleven;
    a character that is no base62 digit; a leading zero on a value that
    is not zero, which is not the shortest form; or a value above the
    largest 64-bit one."""

    kind: CivilizationIdErrorKind

    def __init__(self, kind: CivilizationIdErrorKind) -> None:
        super().__init__(
            {
                "empty": "a civilization id is empty",
                "long": f"a civilization id is more than {_DIGITS} characters",
                "digit": "a civilization id holds a character that is not 0-9, A-Z or a-z",
                "leading_zero": "a civilization id has a leading zero",
                "overflow": "a civilization id is above the largest 64-bit value",
            }[kind]
        )
        self.kind = kind


def parse(text: str) -> int:
    """The 64-bit value `text` spells, read as the Rust's `FromStr`
    reads it and in its order; anything else is the `CivilizationIdError`."""
    if not text:
        raise CivilizationIdError("empty")
    if len(text) > _DIGITS:
        raise CivilizationIdError("long")
    if len(text) > 1 and text[0] == "0":
        raise CivilizationIdError("leading_zero")
    value = 0
    for character in text:
        digit = _ALPHABET.find(character)
        if digit < 0:
            raise CivilizationIdError("digit")
        value = value * 62 + digit
    if value >> 64:
        raise CivilizationIdError("overflow")
    return value


def _checked(text: str) -> str:
    parse(text)
    return text


CivilizationId = Annotated[str, AfterValidator(_checked)]
"""A remote civilization's record, by the hash of what it reaches and as
whom: the one way every relay, every key, reference and attestation,
and every list filter names a record. On the wire a base62 string -
`0-9A-Za-z`, the shortest form, one to eleven characters. The rules of
`CivilizationId.of`:

1. **What it covers.** `civilization` and `identity`, and nothing else: no
   address, no description, no tags, no creator, no time.
2. **The digest.** SHA-256 over the
   canonical bytes of one object
   of five members - `civilization`, `identity`, and `providers`, `ips`
   and `addresses`, each the empty list; the ID is its first eight
   bytes, big-endian.
3. **The three empty lists are hashed as they are.** A record once
   carried three filters of the routes it might be reached by, and
   they were hashed here. None has them now. They stay in the
   digest, empty, so that the ID of two identities is what it was
   for a record that had no filter: a record made again is the
   record it was, and whatever named the one names the other.
4. **What it buys.** The ID names the target. A record cannot be
   changed to reach another civilization, or as another account, under
   the same ID - its description, its address and its tags change
   - so a hop that resolves an ID resolves exactly the record the
   caller meant, or none.

# The string

The value in base62, most significant digit first, with no leading
zero but for `0` itself: each ID has exactly one spelling. A string
of any other character, empty, longer than eleven, with a leading
zero, or above `u64.MAX` is not an ID."""


def to_string(value: int) -> CivilizationId:
    """The base62 string of a 64-bit value, most significant digit first,
    with no leading zero but for `0` itself: each ID has exactly one
    spelling. The Rust's `Display`."""
    if not 0 <= value <= 0xFFFF_FFFF_FFFF_FFFF:
        raise ValueError(f"{value} is no 64-bit value")
    digits: list[str] = []
    while True:
        value, digit = divmod(value, 62)
        digits.append(_ALPHABET[digit])
        if value == 0:
            break
    return "".join(reversed(digits))


def of(civilization: Identity, identity: Identity) -> CivilizationId:
    """The ID of the record reaching `civilization` as `identity`. The rules:

    1. **What it covers.** `civilization` and `identity`, and nothing else: no
       address, no description, no tags, no creator, no time.
    2. **The digest.** SHA-256 over the canonical bytes (see
       `shared.canonical.bytes`) of one object of five members —
       `civilization`, `identity`, and `providers`, `ips` and `addresses`,
       each the empty list; the ID is its first eight bytes,
       big-endian.
    3. **The three empty lists are hashed as they are.** A record once
       carried three filters of the routes it might be reached by, and
       they were hashed here. None has them now. They stay in the
       digest, empty, so that the ID of two identities is what it was
       for a record that had no filter: a record made again is the
       record it was, and whatever named the one names the other.
    4. **What it buys.** The ID names the target. A record cannot be
       changed to reach another civilization, or as another account, under
       the same ID — its description, its address and its tags change
       — so a hop that resolves an ID resolves exactly the record the
       caller meant, or none."""
    # Rules 2 and 3: the five as one object, canonical, hashed.
    value: dict[str, object] = {
        "civilization": civilization.model_dump(mode="json"),
        "identity": identity.model_dump(mode="json"),
        "providers": [],
        "ips": [],
        "addresses": [],
    }
    digest = hashlib.sha256(canonical.bytes(value)).digest()
    return to_string(int.from_bytes(digest[:8], "big"))
