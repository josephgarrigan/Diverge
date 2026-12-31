"""Which kinds of item a logs read is narrowed to."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict

from .item_type import ItemType

__all__ = ["Types", "TYPES", "Include", "Exclude", "Every", "admits"]


class Include(Strict):
    """Only the kinds listed: `include`, and no other member."""

    include: list[ItemType]
    """The kinds sent."""


class Exclude(Strict):
    """Every kind but those listed: `exclude`, and no other member."""

    exclude: list[ItemType]
    """The kinds not sent."""


class Every(Strict):
    """Every kind: no member at all."""


Types = Annotated[Include | Exclude | Every, Field(union_mode="left_to_right")]
"""The kinds of item a logs read sends: those listed, every one but those
listed, or every one. Exactly one of the three, by shape. In a request
it is flattened, so `include` and `exclude` are the request's own
members and not an object beneath one. The rules:

1. **One of three shapes.** Untagged: the member `include` and no
   `exclude`; the member `exclude` and no `include`; or neither. Each is
   a variant, and a variant admits no member it does not name.
2. **`include`** sends an item whose kind is any one of those listed.
   An empty list sends nothing.
3. **`exclude`** sends an item whose kind is none of those listed. An
   empty list sends every item.
4. **Neither** is no narrowing: every kind is sent, as if every kind
   were included and none excluded. It is the default.
5. **Both is none of the three**, and does not decode. So is a member
   that is no list of kinds. Neither is ever read as another shape.
6. **A member the request does not name is none of the three either**:
   flattened into a request, this is handed every member the request's
   own fields did not take, and no variant admits one it does not name.
7. **A kind is its name**, as the item's own `type` carries it: see
   `ItemType`. A kind the log read does not have is listed to no effect:
   included, it matches nothing; excluded, it rules nothing out."""

TYPES: TypeAdapter[Include | Exclude | Every] = TypeAdapter(Types)


def admits(types: Include | Exclude | Every, name: str) -> bool:
    """Whether an item of the kind `name` is sent: rules 2 to 4 and 7."""
    if isinstance(types, Include):
        return name in types.include
    if isinstance(types, Exclude):
        return name not in types.exclude
    return True
