"""The list response: an agent added, changed or removed, the word
that the list is whole, unauthorized, or a failure.

`Frame` is what a response frame holds - one `Agent` as it
comes to be listed, changes, or goes, the word, unauthorized, or a
failure. `Agent` is one agent as the civilization
holds it - its name, its template and its number among the agents
made from it, who made it - its `creator`
- its activity, its provider, its log's last number, the tools
attached to it, and its tags."""

from .agent import *  # noqa: F403
from .frame import *  # noqa: F403
from .listing import *  # noqa: F403
