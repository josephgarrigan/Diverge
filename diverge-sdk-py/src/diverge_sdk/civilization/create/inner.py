"""The members an agent's create names beside its name."""

from __future__ import annotations


from diverge_sdk._model import Model

__all__ = ["Inner"]


class Inner(Model):
    """Everything a create names beside the name: the template. No account
    and no provider is among them: no container holds the one, and the
    civilization chooses the other at each start. Flattened into an
    agent's create, so its members are the request's own: the request
    extends this."""

    template: str
    """The template the container is made from, by its id: the hash an
    agents `templates.create` answered. An id no agent template of the
    caller's has is the create's error. Everything the template says is
    the container's for its life."""
