"""Sending messages to the agent.

The caller opens a channel with `request.Request`, a batch of messages
for the agent, in order (or one decision), and the provider answers
once, with one `response.Frame` naming the batch's fate, whenever that
fate is known: handed to the agent's program, or the error, when the
agent refused it or no run could start on it. Then the finish. A run
ending does not lose a batch: what it left waiting starts the next.
Nothing withdraws a batch once sent.

This is the one way into an agent. With no loop running, the batch
starts one; with a loop running, the batch is queued, not injected, and
is delivered as the agent's program accepts it onto its own queue.
Nothing about this interrupts anything, ever. A structured decision is
handed over the same way, by its own kind's rule: it starts a run, or
joins one a decision started, and waits for any other (see
`request.Request`). What the agent says rides
the run scope's own main stream, and no channel carries it.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        request as request,
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('request', 'response', ))
