"""How much a deployed container is using: the daemon's one answer to a
poll.

Four requests ask it (`memory_usage` and `disk_usage` of an agent and of
a tool) and each is answered with one `Frame`. The rules, the same for
all four:

1. **The container that runs now, and no other.** A thing with no
   container running is `not_deployed`: nothing is started for the
   question, and nothing is kept up for it.
2. **Not a use.** The question does not put off the end of a container
   that is idle.
3. **The provider's count, passed on.** The daemon keeps nothing of it:
   no last answer, no peak, no mean.
4. **A provider that does not count is not asked.** The daemon reads
   the provider's capabilities and says `unsupported` of a count they do
   not hold out. One whose capabilities hold the count out and which
   answers that it does not is an `error`, never `unsupported`.
5. **Another daemon's tool has no container here.** A tool an agent
   lists from another daemon runs there, and naming one is `not_found`.
6. **The `usage` action** of the thing's kind of grant allows both
   questions."""

from diverge_sdk.shared.containers.usage.response.usage import Usage as Usage

from .frame import *  # noqa: F403
