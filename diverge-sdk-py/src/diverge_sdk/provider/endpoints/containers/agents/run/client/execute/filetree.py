"""The container's tree, watched."""

from __future__ import annotations

from typing import Literal, TypeAlias

from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.filetree.response import frame as filetree_response

from .....client.answered.answered import Item, Refusal
from .....client.streams.channel_stream import ChannelStream
from ...server.channel_response.filetree import frame as filetree_frame

__all__ = ["Filetree", "FiletreeStream"]


def Filetree(payload: bytes) -> Item[filetree_response.Frame] | Refusal[shared_error.Error] | Literal["too_large"]:
    """A snapshot, then every change, until the watch ends; an error is
    the tree that could not be watched, or is no longer."""
    answer = filetree_frame.decode(payload)
    if answer == "too_large":
        return "too_large"
    if isinstance(answer, filetree_frame.Filetree):
        return Item(answer.filetree)
    return Refusal(answer.error)


FiletreeStream: TypeAlias = ChannelStream[filetree_response.Frame, shared_error.Error]
"""The changes on the container's tree, for as long as the watch
lasts."""
