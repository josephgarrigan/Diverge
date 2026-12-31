"""What one entry of a tool's log holds."""

from __future__ import annotations

from typing import Annotated, Literal

from mcp_types import CallToolResult, ReadResourceResult
from pydantic import Field, PlainSerializer, TypeAdapter

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization.authorizer.authorizer import Authorizer
from diverge_sdk.civilization.lifecycle import Cause, Reason
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.error import Error, JsonValue
from diverge_sdk.shared.identity import Identity
from diverge_sdk.shared.mcp._json import plain
from diverge_sdk.shared.mcp.attestation.caller import Caller

__all__ = [
    "Item",
    "ITEM",
    "DeployedItem",
    "ActiveItem",
    "InactiveItem",
    "UndeployedItem",
    "CallItem",
    "CallResultItem",
    "CallErrorItem",
    "CallInterruptedItem",
    "ReadItem",
    "ReadResultItem",
    "ReadErrorItem",
    "ReadInterruptedItem",
    "NotificationItem",
    "ErrorItem",
    "CommandItem",
]

_U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class DeployedItem(Model):
    """The tool's container came up on a provider: `deployed`, beside
    the members of `lifecycle.Deployed`."""

    type: Literal["deployed"] = "deployed"
    identity: Identity
    """See `lifecycle.Provider.identity`."""
    cause: Cause
    """See `lifecycle.Deployed.cause`."""


class ActiveItem(Model):
    """An ask came in while none was in flight: `active`."""

    type: Literal["active"] = "active"


class InactiveItem(Model):
    """The last ask in flight was answered: `inactive`."""

    type: Literal["inactive"] = "inactive"


class UndeployedItem(Model):
    """The tool's container went down, and why when unexpectedly:
    `undeployed`, beside the members of `lifecycle.Undeployed`."""

    type: Literal["undeployed"] = "undeployed"
    identity: Identity
    """See `lifecycle.Provider.identity`."""
    reason: Reason | None = Field(default=None, exclude_if=is_none)
    """See `lifecycle.Undeployed.reason`."""
    interrupted: bool
    """See `lifecycle.Undeployed.interrupted`."""


class CallItem(Model):
    """A tool call: `call`, beside the members of `Call`."""

    type: Literal["call"] = "call"
    caller: Caller
    """See `Call.caller`."""
    name: str
    """See `Call.name`."""
    arguments: dict[str, JsonValue] | None = Field(default=None, exclude_if=is_none)
    """See `Call.arguments`."""


class CallResultItem(Model):
    """A tool call's result: `call_result`, beside the members of
    `CallResult`."""

    type: Literal["call_result"] = "call_result"
    call: _U64
    """See `CallResult.call`."""
    result: Annotated[CallToolResult, PlainSerializer(plain)]
    """See `CallResult.result`."""


class CallErrorItem(Model):
    """A tool call that failed: `call_error`, beside the members of
    `CallError`."""

    type: Literal["call_error"] = "call_error"
    call: _U64
    """See `CallError.call`."""
    error: shared_error.Error
    """See `CallError.error`."""


class CallInterruptedItem(Model):
    """A tool call the run went down under: `call_interrupted`."""

    type: Literal["call_interrupted"] = "call_interrupted"
    call: _U64
    """See `CallInterrupted.call`."""


class ReadItem(Model):
    """A resource read: `read`, beside the members of `Read`."""

    type: Literal["read"] = "read"
    caller: Caller
    """See `Read.caller`."""
    uri: str
    """See `Read.uri`."""


class ReadResultItem(Model):
    """A resource read's result: `read_result`."""

    type: Literal["read_result"] = "read_result"
    read: _U64
    """See `ReadResult.read`."""
    result: Annotated[ReadResourceResult, PlainSerializer(plain)]
    """See `ReadResult.result`."""


class ReadErrorItem(Model):
    """A resource read that failed: `read_error`."""

    type: Literal["read_error"] = "read_error"
    read: _U64
    """See `ReadError.read`."""
    error: shared_error.Error
    """See `ReadError.error`."""


class ReadInterruptedItem(Model):
    """A resource read the run went down under: `read_interrupted`."""

    type: Literal["read_interrupted"] = "read_interrupted"
    read: _U64
    """See `ReadInterrupted.read`."""


class NotificationItem(Model):
    """A notification the tool sent: `notification`."""

    type: Literal["notification"] = "notification"
    to: Caller
    """See `Notification.to`."""
    notification: JsonValue
    """See `Notification.notification`."""


class ErrorItem(Model):
    """An error the civilization met keeping the tool: `error`."""

    type: Literal["error"] = "error"
    error: shared_error.Error
    """See `Error.error`."""


class CommandItem(Model):
    """A request the tool put to the civilization: `command`, beside the
    members of `command_log.Command`."""

    type: Literal["command"] = "command"
    path: str
    """See `command_log.Command.path`."""
    request: JsonValue
    """See `command_log.Command.request`."""
    authorizer: Authorizer
    """See `command_log.Command.authorizer`."""
    authorized: bool
    """See `command_log.Command.authorized`."""
    authorizer_error: Error | None = Field(default=None, exclude_if=is_none)
    """See `command_log.Command.authorizer_error`."""
    authorizer_message: str | None = Field(default=None, exclude_if=is_none)
    """See `command_log.Command.authorizer_message`."""


Item = Annotated[
    DeployedItem
    | ActiveItem
    | InactiveItem
    | UndeployedItem
    | CallItem
    | CallResultItem
    | CallErrorItem
    | CallInterruptedItem
    | ReadItem
    | ReadResultItem
    | ReadErrorItem
    | ReadInterruptedItem
    | NotificationItem
    | ErrorItem
    | CommandItem,
    Field(discriminator="type"),
]
"""One item of a tool's log, told apart by `type`, snake case. The
rules:

0. **The run's life.** `deployed`, `active`, `inactive` and
   `undeployed` are kept as `lifecycle` states, in the same JSON an
   agent's log keeps them in: every ask falls inside a run's `deployed`
   ... `undeployed`.
1. An ask (a `call` or a `read`) is kept when the civilization routes it to a
   deployed run, before the tool is asked; its answer when the tool
   answers, naming the ask by its `logs_index`. An ask the run went down
   under is answered `call_interrupted` or `read_interrupted`, just
   before the run's `inactive` and `undeployed`. Every ask is answered
   exactly once in the log.
2. `active` is kept just before an ask while no other ask is in flight,
   and `inactive` just after the answer that leaves none in flight.
3. A `notification` is kept once per notification the tool sends; it is
   no ask's, and moves nothing in flight.
4. An `error` is the civilization's own, met keeping the tool, never an ask's
   answer.
5. A `command` is a request the tool's own container put to the civilization,
   kept as `command_log` states; it moves nothing in flight."""

ITEM: TypeAdapter[
    DeployedItem
    | ActiveItem
    | InactiveItem
    | UndeployedItem
    | CallItem
    | CallResultItem
    | CallErrorItem
    | CallInterruptedItem
    | ReadItem
    | ReadResultItem
    | ReadErrorItem
    | ReadInterruptedItem
    | NotificationItem
    | ErrorItem
    | CommandItem
] = TypeAdapter(Item)
