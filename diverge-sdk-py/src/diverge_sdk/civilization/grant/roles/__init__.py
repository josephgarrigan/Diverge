"""Grants over roles.

What a role may allow over roles, in the shapes `grant` states:
`Make` and `Over`, defined once in `shared.permission` and re-exported;
and `Permission`, one grant's worth, reaching every one, or as far as
the family's own list `Filter`, read as a test lets through."""

from diverge_sdk.shared.permission.roles.make import Make as Make
from diverge_sdk.shared.permission.roles.over import Over as Over

from .permission import *  # noqa: F403
