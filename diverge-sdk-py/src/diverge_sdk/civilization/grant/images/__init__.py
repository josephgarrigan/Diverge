"""Grants over images: the civilization's Stores, provider by provider.

What a role may allow over images, in the shapes `grant` states:
`Action`, defined once in `shared.permission` and re-exported;
and `Permission`, one grant's worth, reaching every one, or as far as
a `providers.Reach`: the providers named by identity, those whose records carry some tags, or both lets through."""

from diverge_sdk.shared.permission.images.action import Action as Action

from .permission import *  # noqa: F403
