"""What a server's response frame carries for a message."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.logs.entry import Entry
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.containers.info.structured_decisions import Lacking
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant",
    "UnsupportedModalities",
    "Item",
    "encode",
    "decode",
]

_ENTRY: TypeAdapter[Entry] = TypeAdapter(Entry)


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `8`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `9`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `2`. The request was not delivered and will not
    be. See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


class UnsupportedModalities(Strict):
    """The request carries what the agent's image does not take: by
    `Lacking`, the modalities its prompt carries and the image's
    `prompt_modalities` state as `false`, and (a structured decision's)
    those its questions' instructions carry and `instruction_modalities`
    state as `false`, and those its choices carry and
    `choice_modalities` state as `false`. At least one of the three
    lists is not empty; a chat message's `instruction` and `choice`
    always are. The whole request is refused, the text in it included.
    Tag `4`."""

    unsupported_modalities: Lacking


class Item(Strict):
    """One item of the agent's log, as a logs read gives it (an `Entry`
    of the agent's kind): sent to a request that watches, from its echo
    on. Tag `6`."""

    item: Entry


Frame = (
    Literal["delivered", "unauthorized"]
    | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
    | Literal["no_chat"]
    | UnsupportedModalities
    | Literal["no_structured_decisions"]
    | Item
    | Literal["dropped"]
)
"""A message's answer: its fate, or - watched - what the agent's log
took of it.

A payload leads with one byte saying which - `0` for
`Delivered`, `1` for
`Unauthorized`, `8` for
`UnauthorizedWithError`, `9` for
`UnauthorizedWithMessage`, `2` for
`Error`, `3` for `NoChat`, `4` for
`UnsupportedModalities`, `5` for
`NoStructuredDecisions`, `6` for
`Item`, `7` for `Dropped` - and only the
error, the modalities and the item carry anything after it.

# Unwatched

One answer per scope, before the finish that ends it - but the
reply comes when the fate is known, which may be long after the
ask: a message for a sleeping agent waits for its run to start,
and either kind waits for everything ahead of it to be handed over
and for a run of the other kind to end; nothing times either out.
`Delivered` is the agent's program having it.
The agent's answers to a structured decision are not this answer:
they are read in its log, or by watching.

# Watched

A request whose `watch` is `true` is answered with the part of the
agent's log that is the request's, each item one
`Item` carrying the `Entry` a
`logs` read of the agent gives
for it - the same JSON, line for line - in the log's order. The
rules:

1. **Nothing before the echo.** No `Delivered`
   is sent, and no item the log took before the request's echo.
2. **The echo is first.** For a chat message, the first user part
   the log kept of it - an item whose `type` is one of the five
   `user_*` content kinds; for a structured decision, its
   `user_structured_decisions` item. The agent's program says it
   as it takes the request up.
3. **Then every item the log takes after it**, whatever it is of -
   the rest of the request's user parts, what the agent says, its
   tool calls, another sender's message that joined the same run,
   an error - up to and including the last, which is:
   - for a chat message, the first `inactive` after the echo: the
     agent ceased working, the end of the run the echo landed in.
     A container that goes down under the run keeps `inactive`
     before its `undeployed`, and the `inactive` is the last;
   - for a structured decision, the
     `structured_decisions_response` whose `id` is the echoed
     decision's - the answer that carried its key - where one
     comes; else the first `inactive`, as for a chat message. Which
     it was is the last item's `type`.
4. **Then the finish.** A cancel finishes the scope sooner, and so
   does the agent's deletion; the items sent precede the finish.
   An item deleted from the log before it was sent is not sent, and
   where the first `inactive` is one, the finish comes without it.
5. **A request that reaches no echo has one answer**, with nothing
   before it, then the finish: any of the unwatched answers save
   `Delivered` - the request was refused, or
   failed on its way - or `Dropped`.

# Dropped

`Dropped` is the answer to a watched request the
agent's program accepted and never echoed: the run it was
delivered into is over - or went on, through the agent ceasing
work twice since the delivery - and the log kept nothing of it.
It will not be echoed later: a request belongs to the one run it
was delivered into, and the civilization no longer knows it by then.
The wait a request makes before it is delivered - for a run to
start, for a run of the other kind to end - counts for nothing
here: the runs that come and go meanwhile are not its own.

# What the agent's image says

The civilization holds the request to the agent's image's `/.diverge/DIVERGE.md`,
as it has it on record, before anything is sent on:
`NoChat` or
`NoStructuredDecisions` where the
image states `false` to the request's kind, and
`UnsupportedModalities` where the
request carries what the image does not take. Either way the
request reached no provider and no container, nothing was started
for it, and the agent's log has no line of it.

# A finish with nothing before it

A request the civilization could not read, as
`endpoints` states; or a watch the
client cancelled, or whose agent was deleted, before the echo.

# Error

An `Error` is the absence of a delivery: no agent of
the client's is the one named, a structured decision's questions
are not valid - the error's `kind` is `questions`, and it names the
question - the agent refused the request's content, or no run
could start on it, in the civilization's or the agent's own words.

# Unauthorized

`Unauthorized`,
`UnauthorizedWithMessage` and
`UnauthorizedWithError` are answers
every endpoint has: the authorizer of whoever the request is served
for refused it, saying more or not,
or gave no answer, and nothing was done. Each
comes alone, with nothing before it, then the finish. Nothing is
retried. See `authorizer`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload - `{"found":...}`, `{"error":...}` - and
a bare variant the string alone - `"not_found"`. The wire is the
tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

DELIVERED = 0
UNAUTHORIZED = 1
UNAUTHORIZED_WITH_ERROR = 8
UNAUTHORIZED_WITH_MESSAGE = 9
ERROR = 2
NO_CHAT = 3
UNSUPPORTED_MODALITIES = 4
NO_STRUCTURED_DECISIONS = 5
ITEM = 6
DROPPED = 7

_BARE: dict[str, int] = {
    "delivered": DELIVERED,
    "unauthorized": UNAUTHORIZED,
    "no_chat": NO_CHAT,
    "no_structured_decisions": NO_STRUCTURED_DECISIONS,
    "dropped": DROPPED,
}


def encode(frame: Frame) -> bytes:
    """A tag, and, for the error, the modalities and the item, that
    variant's own JSON."""
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if isinstance(frame, UnsupportedModalities):
        return tagged(UNSUPPORTED_MODALITIES, json(frame.unsupported_modalities))
    if isinstance(frame, Item):
        return tagged(ITEM, json(frame.item, _ENTRY))
    return tagged(_BARE[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DELIVERED:
        return "delivered"
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == NO_CHAT:
        return "no_chat"
    if tag == UNSUPPORTED_MODALITIES:
        return UnsupportedModalities(unsupported_modalities=parse(Lacking, rest))
    if tag == NO_STRUCTURED_DECISIONS:
        return "no_structured_decisions"
    if tag == ITEM:
        return Item(item=parse(_ENTRY, rest))
    if tag == DROPPED:
        return "dropped"
    raise DecodeError("unexpected_tag", tag)
