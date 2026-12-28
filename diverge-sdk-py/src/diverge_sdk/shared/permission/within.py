"""Every one, or only these."""

from __future__ import annotations

from typing import Annotated, Any, Literal, Protocol, TypeVar, Union

from pydantic import AfterValidator, Field
from typing_extensions import TypeAliasType

__all__ = ["Within", "Only", "mixed", "is_any"]

T = TypeVar("T")


class Only(Protocol):
    """What a `Within` may hold as its `T`, and what of it a `within`
    refuses. The rules, which are the civilization's for every grant's reach:

    1. **A grant reaches all, exactly these, or by tags, and never two
       of them.** `"any"` is all. A `T` that names records reaches
       exactly those; a `T` that names tags reaches by them.
    2. **Naming records and naming tags together is refused**, and so is
       naming records by two different members at once: such a `within`
       would have to say whether it meant both or either, and it is not
       left to be supposed. It does not validate.
    3. **Either is two grants.** Grants only add, and none takes from
       another.
    4. **Everything else a `T` holds narrows.** A filter's other members
       (by creator, by template, by what is running) may stand beside
       either form or alone, and all must hold.

    `mixed` is why a value breaks rule 2, or `None` where it does not. A
    `T` with no such members (a list of tags to touch) has no `mixed`
    method at all, and is never refused."""

    def mixed(self) -> str | None:
        """Why this may not be a `within`, by rule 2; `None` when it may."""
        ...


def mixed(naming: list[bool], tags: bool) -> str | None:
    """Rule 2 of `Only`, for a filter whose record-naming members are
    `naming` (each whether it is given) and whose tags are given or not."""
    named = sum(1 for given in naming if given)
    if named > 1:
        return "a `within` names records by more than one member: name them by one, and write a grant for each other"
    if named == 1 and tags:
        return "a `within` names records and tags together: a grant reaches exactly the records it names, or by tags, never both; write one grant for each"
    return None


def _only(value: Any) -> Any:
    """Rule 2 of `Only`, held at validation: a `T` with a `mixed` that
    says why is refused, as the Rust's deserializer refuses it."""
    check = getattr(value, "mixed", None)
    if callable(check):
        why = check()
        if isinstance(why, str):
            raise ValueError(why)
    return value


def is_any(within: object) -> bool:
    """Whether this is `"any"`: what a member left absent means."""
    return within == "any"


Within = TypeAliasType(
    "Within",
    Annotated[Union[Literal["any"], T], Field(union_mode="left_to_right"), AfterValidator(_only)],
    type_params=(T,),
)
"""How far a grant reaches, or which tags it may touch: every one there
is, or only what `T` names. Flat on the wire: the string `"any"`, or `T`
as it is (a filter object, a list of tags). `"any"` is no filter and no
list, so the two shapes never collide; a string that is not `"any"`
does not validate. A `T` that is `Only` is held to its rule 2. A member
left absent is `"any"`, the default."""
