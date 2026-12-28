"""Grants over the database's compartments.

What a role may allow over the database's compartments, in the shapes `grant` states:
`Over`, defined once in `shared.permission` and re-exported;
and `Permission`, one grant's worth, reaching every one, or as far as
the family's own list `Filter`, read as a test lets through."""

from diverge_sdk.shared.permission.postgres_compartments.over import Over as Over

from .permission import *  # noqa: F403
