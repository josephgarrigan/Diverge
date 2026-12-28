"""Every one, exactly these, or those the tags let through."""

from __future__ import annotations

from typing import Annotated, Literal, TypeVar, Union

from pydantic import Field
from typing_extensions import TypeAliasType

from .tags import Tags

__all__ = ["Reach"]

L = TypeVar("L")

Reach = TypeAliasType(
    "Reach",
    Annotated[Union[Literal["any"], L, Tags], Field(union_mode="left_to_right")],
    type_params=(L,),
)
"""How far a grant a container's program declares reaches, over one
kind of thing: every one of the kind, exactly the ones listed, or only
those the `Tags` let through. `L` is the kind's own list (its `Listed`,
an object of one member naming the records one by one). The rules:

1. **One of three, and never two.** Flat on the wire: the string
   `"any"`; the kind's list as it is, `{"ids":[...]}`,
   `{"agents":[...]}`; or the tags as they are,
   `{"all_tags":[...],"any_tags":[...]}`. A list has its one member and
   no other, and the tags refuse it, so an object is one or the other
   and never both.
2. **A list reaches exactly what it lists**, whatever the tags of what
   it lists, judged at every request. A record that does not exist, or
   no longer does, is reached by nothing. An empty list reaches
   nothing.
3. **Either is two grants.** A tool that is to reach these records and
   also everything tagged so declares one grant for each: grants only
   add, and no grant takes from another.
4. **A string that is not `"any"` does not validate**, and neither does
   an object that is neither form.

A list names records, and a record is one civilization's: an image that lists
any reads them out of the arguments it was registered with, and declares
one list here and another there. The shapes are tried in order, as
serde tries them: the word, then the list, then the tags. A member left
absent is `"any"`, the default."""
