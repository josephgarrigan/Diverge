"""Create request data.

What a caller hands the civilization to create an agent under a name, in
one `civilization.create.Inner` flattened into the `Frame`: the template
the agent is made from, and the name. `Image` is the shape an agent
template and a tool template name their image by (a digest, and the
`Reference`s under which its bytes may be fetched). The civilization's own
definitions, not the provider's container request."""

from .frame import *  # noqa: F403
from .image import *  # noqa: F403
from .reference import *  # noqa: F403
