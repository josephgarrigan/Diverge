"""Grants over providers.

The civilization's providers are its records, each one provider it works with.
What a grant may ask over them, in the shapes `permission` states:
`Make`, the action that records one; `Over`, the actions over the
records - reading, listing, asking them for images, changing, deleting,
enabling and disabling one - reaching all, those listed, or by tags; and
`Permission`, one grant's worth of either, or of tagging.

Its own files are flattened into it, so everything is named through this
module and not through the file it lives in."""

from .listed import *  # noqa: F403
from .make import *  # noqa: F403
from .over import *  # noqa: F403
from .permission import *  # noqa: F403
