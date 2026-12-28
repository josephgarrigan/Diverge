"""An agent's log: everything its conversation has carried.

The civilization keeps, for every agent it runs, every chunk the agent's run
streamed (the user parts of each message that landed, each with who
sent the message, everything the agent said, its tool calls and their
answers, its notifications), every error the run answered
with, when the agent's container came up on a provider, and which, when
it began and ceased working, and when the container went down and why,
each under an index that counts up and the time it was kept. The log
outlives the run: it is the civilization's, kept until the agent is deleted,
and read by `logs`.

`ItemWrapper` is one entry of the log: its index, its time, and the
`Item` it holds: a `User` part with who sent it, another chunk, an
`Error`, or the run's life as `lifecycle` states it: `Deployed` on a
provider, `Active` and `Inactive` again, and `Undeployed`. `Provider` is
what a deployment says of the provider, and `Identity` is who it is.
`ItemType` names the kinds."""

from diverge_sdk.civilization.lifecycle.provider import Provider as Provider
from diverge_sdk.civilization.lifecycle.reason import Reason as Reason

from .identity import *  # noqa: F403
from .active import *  # noqa: F403
from .answer import *  # noqa: F403
from .command import *  # noqa: F403
from .deployed import *  # noqa: F403
from .error import *  # noqa: F403
from .inactive import *  # noqa: F403
from .undeployed import *  # noqa: F403
from .structured_decisions_response import *  # noqa: F403
from .user import *  # noqa: F403
from .user_structured_decisions import *  # noqa: F403
from .item import *  # noqa: F403
from .item_type import *  # noqa: F403
from .item_wrapper import *  # noqa: F403
