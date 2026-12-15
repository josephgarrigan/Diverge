"""The five things an agent asks of an MCP server, and the one its side
says when it is done with one.

`list_tools`, `list_resources`, `call_tool` and `read_resource` are one
exchange each: a request opens a channel and one frame answers it.
`notifications` is the fifth and the odd one: nothing is asked, and
frames arrive for as long as the channel lives. `close_session` is the
sixth, and is not MCP's: it travels only toward a tool container, and
ends the caller's session there; see `session`.

Five, because that is what an MCP server is, once the transport is
taken off it: Streamable HTTP has ONE url, POSTed to for the first four
and opened with a bare `GET` for the fifth. The verb is the whole of
the distinction there; a tag byte is the whole of it here. They are
shared because more than one scope carries them, in more than one
direction.

Who is on the other side rides `_meta`: a container never addresses
one server over another, and the caller merges its servers into one
list, each tool's names under the name its own server gives itself (see
`prefix`). So the caller says who is which, under one key, `KEY`
(`diverge.network`), whose value is one object tagged `kind`: the
`attestation.Caller` on a request and the `attestation.Tool` on an
answer (`kind` `tool`, with the tool's image, its template and whose it
is; those of a tool another daemon runs as the daemon that runs it told
on the connect), set by `attest`, and the one that says so is the
daemon. The
daemon replaces a value set under the key and leaves every other key as
it was sent. The side that receives it reads it back through
`attestation`.

MCP's own shapes (params, results, content blocks, notifications, the
JSON-RPC `ErrorData`) are `mcp_types`'s, written as rmcp writes them:
members that are `None` or were never set are left out. A frame's
decode failure is `wire.decode.DecodeError`; the Rust's `FrameError`
is that one error here.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .meta import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        attestation as attestation,
        call_tool as call_tool,
        close_session as close_session,
        list_resources as list_resources,
        list_tools as list_tools,
        notifications as notifications,
        prefix as prefix,
        read_resource as read_resource,
        session as session,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('attestation', 'call_tool', 'close_session', 'list_resources', 'list_tools', 'notifications', 'prefix', 'read_resource', 'session', ))
