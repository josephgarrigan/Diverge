"""Grants over accounts.

What a role may allow over accounts, in the shapes `grant` states:
`Make` and `Over`, defined once in `shared.permission` and re-exported;
and `Permission`, one grant's worth, reaching every one, or as far as
the family's own list `Filter`, read as a test lets through."""

from diverge_sdk.shared.permission.accounts.make import Make as Make
from diverge_sdk.shared.permission.accounts.over import Over as Over

from .permission import *  # noqa: F403
