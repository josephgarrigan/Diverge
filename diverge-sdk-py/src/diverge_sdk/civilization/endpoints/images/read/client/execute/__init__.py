"""Performing the civilization's read scope, rather than describing it.

`execute` opens the scope of one image, reads whether the civilization can
supply it, and where it can hands back an `ExecuteHandle`: the
provider scope's own, since the channels are the same — one method per
ask, and the cancel.

Its own files are flattened into it, so everything is named through
this module and not through the file it lives in."""

from diverge_sdk.provider.endpoints.images.read.client.execute import execute_handle as _source

from .error import *  # noqa: F403
from .execute import *  # noqa: F403

__all__ = ["ExecuteError", "ExecuteErrorKind", "execute", "ExecuteHandle", "More", "End"]  # noqa: F405

ExecuteHandle = _source.ExecuteHandle
"""The held scope: the provider read scope's handle, whose channels this
scope shares byte for byte. See
`provider.endpoints.images.read.client.execute.ExecuteHandle`."""

More = _source.More
"""What a held scope says after its first held: the provider scope's own
type, which only a civilization's scope has more than the end of."""

End = _source.End
"""How a held scope ended: the provider scope's own."""
