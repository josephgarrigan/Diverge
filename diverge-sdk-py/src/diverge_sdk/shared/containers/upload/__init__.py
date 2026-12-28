"""The content of one file on its way in, as a client answers a content
channel with it: its pieces, each of at most `CHUNK_SIZE`, or an error
that abandons that file. A file of zero bytes is one empty piece. The
channel's finish is the end of the file."""

from .frame import *  # noqa: F403
