"""Grants over agents.

What a role may allow over agents, in the shapes `grant` states:
`Make` and `Over`, defined once in `shared.permission` and re-exported;
and `Permission`, one grant's worth, reaching every one, or as far as
the family's own list `Filter`, read as a test lets through."""

from diverge_sdk.shared.permission.agents.make import Make as Make
from diverge_sdk.shared.permission.agents.over import Over as Over

from .permission import *  # noqa: F403
