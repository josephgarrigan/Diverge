"""What a server's response frame carries for a message."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.logs.server.response.entry import Entry
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.containers.info.structured_decisions import Lacking
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "ErrorVariant",
    "UnsupportedModalities",
    "Item",
    "encode",
    "decode",
]

_ENTRY: TypeAdapter[Entry] = TypeAdapter(Entry)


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
    Literal["delivered", "forbidden"]
    | ErrorVariant
    | Literal["no_chat"]
    | UnsupportedModalities
    | Literal["no_structured_decisions"]
    | Item
    | Literal["dropped"]
)
"""A message's answer: its fate, or, watched, what the agent's log took
of it.

A payload leads with one byte saying which (`0` delivered, `1`
forbidden, `2` error, `3` no_chat, `4` unsupported_modalities, `5`
no_structured_decisions, `6` item, `7` dropped) and
only the error, the modalities and the item carry anything after it.

UNWATCHED: one answer per scope, before the finish that ends it; but
the reply comes when the fate is known, which may be long after the
ask: a message for a sleeping agent waits for its run to start, and
either kind waits for everything ahead of it to be handed over and for
a run of the other kind to end; nothing times either out. `delivered`
is the agent's program having it (the run it started took it, or the
program accepted it onto its own queue); never sent to a request that
watches. The agent's answers to a structured decision are not this
answer: they are read in its log, or by watching.

WATCHED: the part of the agent's log that is the request's, each item
one `item` carrying the `Entry` a logs read of the agent gives for it,
in the log's order. The rules:

1. **Nothing before the echo.** No `delivered` is sent, and no item the
   log took before the request's echo.
2. **The echo is first.** For a chat message, the first user part the
   log kept of it; for a structured decision, its
   `user_structured_decisions` item.
3. **Then every item the log takes after it**, whatever it is of, up to
   and including the last, which is: for a chat message, the first
   `inactive` after the echo; for a structured decision, the
   `structured_decisions_response` whose `id` is the echoed decision's
   (the answer that carried its key), where one comes, else the first
   `inactive`.
4. **Then the finish.** A cancel finishes the scope sooner, and so does
   the agent's deletion; the items sent precede the finish.
5. **A request that reaches no echo has one answer**, with nothing
   before it, then the finish: any of the unwatched answers save
   `delivered`, or `dropped`.

`dropped` is the answer to a watched request the agent's program
accepted and never echoed: the run it was delivered into is over, and
the log kept nothing of it. It will not be echoed later.

WHAT THE AGENT'S IMAGE SAYS: `no_chat` or `no_structured_decisions`
where the image states `false` to the request's kind (or leaves it
out), and `unsupported_modalities` where the request carries what the
image does not take. Either way the request reached no provider and no
container, and the agent's log has no line of it.

A finish with nothing before it is a request the civilization could not read,
or a watch cancelled, or whose agent was deleted, before the echo. An
`error` is the absence of a delivery: no agent of the client's is the
one named, a structured decision's questions are not valid (the
error's `kind` is `questions`), the agent refused the request's
content, or no run could start on it. `forbidden` is an answer every
endpoint has: see `civilization.grant`. As JSON: `"delivered"`,
`{"error":...}`, `{"unsupported_modalities":...}`, `{"item":...}`; the
wire is the tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

DELIVERED = 0
FORBIDDEN = 1
ERROR = 2
NO_CHAT = 3
UNSUPPORTED_MODALITIES = 4
NO_STRUCTURED_DECISIONS = 5
ITEM = 6
DROPPED = 7

_BARE: dict[str, int] = {
    "delivered": DELIVERED,
    "forbidden": FORBIDDEN,
    "no_chat": NO_CHAT,
    "no_structured_decisions": NO_STRUCTURED_DECISIONS,
    "dropped": DROPPED,
}


def encode(frame: Frame) -> bytes:
    """A tag, and, for the error, the modalities and the item, that
    variant's own JSON."""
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
    if tag == FORBIDDEN:
        return "forbidden"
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
