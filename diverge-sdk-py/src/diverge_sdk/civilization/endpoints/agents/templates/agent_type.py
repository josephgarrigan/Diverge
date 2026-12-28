"""What an agent template says of itself beside what every template
says: that it is one."""

from __future__ import annotations

from typing import Literal

from diverge_sdk._model import Model
from diverge_sdk.civilization import template

__all__ = ["AgentType", "Template", "Shown"]


class AgentType(Model):
    """`"type":"agent"`, and nothing beside it: what tells an agent
    template from a tool template with the same image, limits and
    arguments. Flat among the template's members: a template whose
    `type` is anything else does not decode as an agent template."""

    type: Literal["agent"] = "agent"
    """The one word, `"agent"`."""


Template = template.Template[AgentType]
"""An agent template: the civilization's one `civilization.template.Template`, typed
`AgentType`."""

Shown = template.Shown[AgentType]
"""An agent template as a get or a list answers it: the civilization's one
`civilization.template.Shown`, typed `AgentType`."""
