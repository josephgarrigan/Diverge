"""Grants over providers' records.

What a role may allow over providers' records, in the shapes `grant` states:
`Make` and `Over`, defined once in `shared.permission` and re-exported;
and `Permission`, one grant's worth, reaching every one, or as far as
a `providers.Reach`: the providers named by identity, those whose records carry some tags, or both lets through."""

from diverge_sdk.shared.permission.providers.make import Make as Make
from diverge_sdk.shared.permission.providers.over import Over as Over

from .reach import *  # noqa: F403
from .permission import *  # noqa: F403
