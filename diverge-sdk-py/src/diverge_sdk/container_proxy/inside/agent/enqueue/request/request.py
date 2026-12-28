"""What the program's queue is asked to take."""

from __future__ import annotations

from pydantic import TypeAdapter

from diverge_sdk.shared.containers.enqueue.request.item import ITEM, Chat, Item, StructuredDecisions

__all__ = ["Request", "REQUEST"]

Request = Item
"""Take this item onto the queue: the `Item` an enqueue carries, tagged
by `type`, as a `run` is started with it. The rules:

1. Chat joins a chat run, or one the program asked for itself.
   `{"type":"chat","messages":[...]}` is the proxy's chat batches as it
   sends them: one or more messages, in the order their batches carried
   them, each under the key its enqueue carried. The program takes them,
   with anything else waiting, as one user turn at its next seam: the
   content of every message, in order, and the user parts of each under
   its own key, so every sender is still credited in the log.
2. A decision joins a run a decision started.
   `{"type":"structured_decisions","key":...,"content":[...],"questions":[...]}`
   is one decision. The program echoes it as one
   `user_structured_decisions` chunk under its key when it takes it, and
   answers it in one `structured_decisions_response` that carries the
   same key, as the first decision of the run is echoed and answered. A
   program answers several at once where it can, and in any order.
3. Never the other kind. The proxy sends no chat to a run a decision
   started, and no decision to any other run: one waits for the run in
   flight to end.
4. A program may hold an enqueue. It answers when it has taken the item:
   at once, onto a queue of its own, or once it can (a program that
   answers one decision at a time answers the next decision's enqueue
   when it has answered the one in hand). While an enqueue is unanswered
   the proxy sends nothing more. A program that ends its run holding one
   need not answer it: the proxy lets the call go when the run's stream
   ends, and the item starts the next run, as after a `409`. An answer
   sent after the end is not read.

A program that cannot take what it is handed (a block of a kind it does
not take) answers a `4xx` before accepting any of it, in its own words,
and the proxy answers everything the item carried with them."""

REQUEST: TypeAdapter[Chat | StructuredDecisions] = ITEM
"""Reads and writes a `Request`."""
