"""Where a transfer lands.

A transfer (an agent's or a tool's) copies a file or a directory out of its
source into a `Destination`: a path in an agent's container, or a path in a
tool's, and the bytes never reach the client. The destination is
one shape for all, defined here."""

from .destination import *  # noqa: F403
