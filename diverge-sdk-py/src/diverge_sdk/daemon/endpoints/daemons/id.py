"""A remote daemon's record, by what it reaches and as whom."""

from __future__ import annotations

import hashlib
from typing import TYPE_CHECKING, Annotated, Any, Literal

from pydantic import AfterValidator

from diverge_sdk.shared import canonical
from diverge_sdk.shared.identity import Identity

if TYPE_CHECKING:
    from .routes import Routes

__all__ = ["DaemonId", "DaemonIdError", "DaemonIdErrorKind", "parse", "to_string", "of"]

_ALPHABET = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
_DIGITS = 11
"""The most digits a 64-bit value takes in base62."""

DaemonIdErrorKind = Literal["empty", "long", "digit", "leading_zero", "overflow"]


class DaemonIdError(ValueError):
    """A string that is no daemon ID: no characters; more than eleven;
    a character that is no base62 digit; a leading zero on a value that
    is not zero, which is not the shortest form; or a value above the
    largest 64-bit one."""

    kind: DaemonIdErrorKind

    def __init__(self, kind: DaemonIdErrorKind) -> None:
        super().__init__(
            {
                "empty": "a daemon id is empty",
                "long": f"a daemon id is more than {_DIGITS} characters",
                "digit": "a daemon id holds a character that is not 0-9, A-Z or a-z",
                "leading_zero": "a daemon id has a leading zero",
                "overflow": "a daemon id is above the largest 64-bit value",
            }[kind]
        )
        self.kind = kind


def parse(text: str) -> int:
    """The 64-bit value `text` spells, read as the Rust's `FromStr`
    reads it and in its order; anything else is the `DaemonIdError`."""
    if not text:
        raise DaemonIdError("empty")
    if len(text) > _DIGITS:
        raise DaemonIdError("long")
    if len(text) > 1 and text[0] == "0":
        raise DaemonIdError("leading_zero")
    value = 0
    for character in text:
        digit = _ALPHABET.find(character)
        if digit < 0:
            raise DaemonIdError("digit")
        value = value * 62 + digit
    if value >> 64:
        raise DaemonIdError("overflow")
    return value


def _checked(text: str) -> str:
    parse(text)
    return text


DaemonId = Annotated[str, AfterValidator(_checked)]
"""A remote daemon's record, by the hash of what it reaches and as
whom: the one way every relay, every agent's listing of another
daemon's tool, every key,
reference and attestation, and every list filter and grant names a
record. On the wire a base62 string, `0-9A-Za-z`, the shortest form,
one to eleven characters, of a 64-bit value: the first eight bytes,
big-endian, of the SHA-256 of the record's `daemon`, `identity`,
`providers`, `ips` and `addresses`. The daemon computes it and answers
it on an add; this SDK carries it."""


def to_string(value: int) -> DaemonId:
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


def of(daemon: Identity, identity: Identity, routes: Routes) -> DaemonId:
    """The ID of the record reaching `daemon` as `identity` by `routes`.
    The rules:

    1. **What it covers.** `daemon`, `identity`, and the three filters of
       the record's `Routes` (`providers`, `ips`, `addresses`) and nothing
       else: no description, no tags, no creator, no time.
    2. **Absent is empty.** A filter not given hashes as the empty list,
       as `Routes` treats the two alike: both are no filter.
    3. **Sorted and deduplicated.** Each filter is a set, not a sequence:
       `providers` by issuer, then subject; `ips` by their canonical
       JSON, each CIDR block normalised to its network address first, so
       `10.0.0.7/24` is `10.0.0.0/24`; `addresses` as strings.
    4. **The digest.** SHA-256 over the canonical bytes of the normalised
       five, as one object; the ID is its first eight bytes, big-endian.
    5. **What it buys.** The ID names the target. A record cannot be
       changed to reach elsewhere, or as another account, under the same
       ID (only its description and tags change), so a hop that resolves
       an ID resolves exactly the record the caller meant, or none."""
    from diverge_sdk.daemon.endpoints.providers.ip import Cidr

    # Rule 2: absent is empty. Rule 3: each a sorted set.
    providers = sorted({(provider.issuer, provider.subject) for provider in routes.providers or []})
    ips: dict[bytes, Any] = {}
    for ip in routes.ips or []:
        if isinstance(ip, Cidr):
            ip = ip.trunc()
        plain = ip.model_dump(mode="json", by_alias=True)
        ips.setdefault(canonical.bytes(plain), plain)
    addresses = sorted({address.encode("utf-8") for address in routes.addresses or []})
    # Rule 4: the five as one object, canonical, hashed.
    value = {
        "daemon": daemon.model_dump(mode="json"),
        "identity": identity.model_dump(mode="json"),
        "providers": [{"issuer": issuer, "subject": subject} for issuer, subject in providers],
        "ips": [ips[key] for key in sorted(ips)],
        "addresses": [address.decode("utf-8") for address in addresses],
    }
    digest = hashlib.sha256(canonical.bytes(value)).digest()
    return to_string(int.from_bytes(digest[:8], "big"))
