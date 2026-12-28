"""Grants over tool templates.

What a role may allow over tool templates, in four of the shapes `grant`
states: `Make`, the actions that bring one into being, `Over`, the
actions over those that exist, and `Attach`, the actions that give an
agent the tool made from one and take it, all defined once in
`shared.permission` and re-exported; and `Permission`, one grant's worth
of any of them, or of tagging."""

from diverge_sdk.shared.permission.tools_templates.attach import Attach as Attach
from diverge_sdk.shared.permission.tools_templates.make import Make as Make
from diverge_sdk.shared.permission.tools_templates.over import Over as Over

from .permission import *  # noqa: F403
