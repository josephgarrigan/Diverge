"""What an agent that chats says of itself."""

from __future__ import annotations

from diverge_sdk._model import Strict

from .modalities import Modalities

__all__ = ["Chat"]


class Chat(Strict):
    """How an agent's program chats: one member, required, and no other.

    Stated by an agent's image, in the frontmatter's `chat`. The civilization
    holds a message to it: one for an agent whose image states `false`
    is refused, and so is one carrying what `prompt_modalities` does
    not take, see `Modalities.lacking`."""

    prompt_modalities: Modalities
    """What a message to it may carry beside text."""
