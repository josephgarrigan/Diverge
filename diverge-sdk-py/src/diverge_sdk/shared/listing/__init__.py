"""A list stream, and the list a consumer keeps from it.

Every list of the civilization's, and the provider's two, is a stream: an
initial listing, each item as added and then the word that the listing
is whole, and from then on each item come to be listed, listed still
but differing, or listed no more, until the client cancels. What such
a stream tells is one `Change` at a time (the same enum the civilization's
server side diffs a listing into) and what a consumer keeps from it is
a `Listing`: the list as it stands, folded by `Listing.push` the way a
filetree's root is folded by `Root.update`. The fold tells one item
from another by its `Keyed` key, which each listed record states for
itself, beside its definition.
"""

from .change import *  # noqa: F403
from .keyed import *  # noqa: F403
from .listing import *  # noqa: F403
