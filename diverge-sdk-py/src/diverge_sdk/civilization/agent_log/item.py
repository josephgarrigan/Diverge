"""What one log entry holds."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk.provider.endpoints.containers.agents.run.server.response import AgenticLoopChunk

from .active import Active
from .command import Command
from .deployed import Deployed
from .error import Error
from .inactive import Inactive
from .structured_decisions_response import StructuredDecisionsResponse
from .undeployed import Undeployed
from .user import User
from .user_structured_decisions import UserStructuredDecisions

__all__ = ["Item", "ITEM"]

Item = Annotated[
    UserStructuredDecisions
    | StructuredDecisionsResponse
    | User
    | AgenticLoopChunk
    | Error
    | Command
    | Deployed
    | Active
    | Inactive
    | Undeployed,
    Field(union_mode="left_to_right"),
]
"""What the log kept: one user part of a message with who sent it, one
other chunk of the agent's conversation, one error a run answered with,
one request the agent's container put to the civilization, or one step of the
run's life (see `lifecycle`).

Flattened into the `ItemWrapper` that holds it, and every kind carries a
`type` that names it (a chunk its own, the others the strings `error`,
`command`, `deployed`, `active`, `inactive` and `undeployed`), so the
`type` alone says what an item is. A user part carries `sender` beside
its members; no other item does. Untagged, tried in this order, as
serde tries them: a structured decision and its response before a user
part and a chunk, which would each read one too and lose its id."""

ITEM: TypeAdapter[
    UserStructuredDecisions
    | StructuredDecisionsResponse
    | User
    | AgenticLoopChunk
    | Error
    | Command
    | Deployed
    | Active
    | Inactive
    | Undeployed
] = TypeAdapter(Item)
