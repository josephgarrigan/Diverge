"""A structured decision: a prompt and typed questions, answered with
numbers.

Beside chat, the other thing an agent may be asked. A `Decision` is
content, as a chat message's is, and one or more `Question`s, each of
one of three kinds: a choice among options, a score along levels, or a
noul, a single number. The agent's program answers every question at
once with an `Answer` apiece, under the question's id.

The two share one order toward the agent and run apart. A chat message
joins a chat run; a decision starts a run of its own, or joins an open
one that a decision started, and the agent's program answers the
decisions of a run several at once where it can, each answer carrying
its decision's key. Neither joins a run of the other kind: it waits for
that run to end. The container proxy keeps the order, by the `index`
every enqueue of either kind carries: see `enqueue`.

`validate` is what a caller's questions are held to before they are
sent on, and `info.StructuredDecisions.lacking` what their content is
held to.

`Noul`, `Choice` and `Score` are the answers' shapes, as the Rust names
them; the question kinds are `NoulVariant`, `ChoiceVariant` and
`ScoreVariant`.
"""

from .answer import *  # noqa: F403
from .choice_option import *  # noqa: F403
from .decision import *  # noqa: F403
from .question import *  # noqa: F403
from .validate import *  # noqa: F403
