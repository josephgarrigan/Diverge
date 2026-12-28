"""What the program sends: the client frames of the connection, on the
caller's half. `Frame` is a frame as it crosses a wire; `Owned` is the
same frame held, which here, where bytes are always owned, is the same
type."""

from .frame import *  # noqa: F403
from .owned import *  # noqa: F403
