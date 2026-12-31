"""The channels a client opens on a terminal.

The rules:

1. `close` kills the shell: it is the scope's cancel (see
   `wire.cancel`), which the civilization answers with the channel's bare
   finish, and then the scope's.
2. `stdin` and `resize` are each answered by the channel's finish, and
   nothing before it, once done. A client sends its next `stdin` once
   the last is finished, which is what keeps them in order.
3. A channel opened after the shell ended is answered by its finish and
   does nothing.
"""

from __future__ import annotations

from typing import Literal

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.terminal.open import Open
from diverge_sdk.wire import cancel
from diverge_sdk.wire.decode import DecodeError, content, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "Stdin", "Resize", "CLOSE", "STDIN", "RESIZE", "CANCELS", "encode", "decode"]


class Stdin(Strict):
    """Tag `1`: write these bytes to the shell's stdin."""

    stdin: bytes


class Resize(Strict):
    """Tag `2`: set the terminal's size."""

    resize: Open


Frame = Literal["close"] | Stdin | Resize
"""One channel on a terminal: one byte of tag, then nothing for `close`
(tag `0`: kill the shell), the bytes as they are for `stdin`, JSON for
`resize`."""

CLOSE = 0
STDIN = 1
RESIZE = 2

CANCELS = cancel.scope(CLOSE)
"""What the request says of cancels: `close` ends its scope, and none of
its channels is cancelled apart from it."""


def encode(frame: Frame) -> bytes:
    """The tag, then the bytes, the size's JSON, or nothing."""
    if isinstance(frame, Stdin):
        return tagged(STDIN, frame.stdin)
    if isinstance(frame, Resize):
        return tagged(RESIZE, json(frame.resize))
    return tagged(CLOSE)


def decode(data: bytes) -> Frame:
    """A channel request out of its payload: the tag, then what it
    promised."""
    tag, rest = split_tag(data)
    if tag == CLOSE:
        return "close"
    if tag == STDIN:
        return Stdin(stdin=content(rest))
    if tag == RESIZE:
        return Resize(resize=parse(Open, rest))
    raise DecodeError("unexpected_tag", tag)
