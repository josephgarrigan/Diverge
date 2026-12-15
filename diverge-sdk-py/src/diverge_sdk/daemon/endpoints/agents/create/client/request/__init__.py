"""Create request data.

What a caller hands the daemon to create an agent under a name, in one
`daemon.create.Inner` flattened into the `Frame`: the template the agent is made from, and what is the
agent's own beside it: a provider where the template names none,
`VolumeMount`s on the provider in effect, `FuseMount`s from whichever
providers hold them, and the name. `Provider` is the pin a template
carries: a provider and its volume mounts together. `Image` is the shape
an agent template and a tool template name their image by (a digest, and the
`Reference`s under which its bytes may be fetched). The daemon's own
definitions, not the provider's container request."""

from .frame import *  # noqa: F403
from .fuse_mount import *  # noqa: F403
from .image import *  # noqa: F403
from .provider import *  # noqa: F403
from .reference import *  # noqa: F403
from .volume_mount import *  # noqa: F403
