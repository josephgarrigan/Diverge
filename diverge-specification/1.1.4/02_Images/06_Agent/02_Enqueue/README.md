---
summary: 'POST /enqueue hands a running loop one further item of its own kind: chat messages to a loop that chat messages or the program started, one structured decision to a loop that a structured decision started; its body is one JSON object tagged by its member type; the program answers 204 once it holds the item, at once or later; 409 and the body {"kind":"closed"}, the loop having ended; or another 4xx, the item refused.'
files:
  enqueue: diverge-sdk-rs/src/container_proxy/inside/agent/enqueue/mod.rs
  request: diverge-sdk-rs/src/container_proxy/inside/agent/enqueue/request/request.rs
  item: diverge-sdk-rs/src/shared/containers/enqueue/request/item.rs
  message: diverge-sdk-rs/src/shared/containers/enqueue/request/message.rs
---

`POST /enqueue` hands a [loop](../#the-loop) that is running one
further item of the loop's own kind. The proxy hands chat messages to
a loop that chat messages started, or to a
[run of the program's own](../01_Run/#a-run-of-the-programs-own), and
hands one structured decision to a loop that a structured decision
started. This section states the request, the queue the program keeps,
and what each status means.

## The request

The proxy sends `POST /enqueue` with the header
`Content-Type: application/json`. The body is exactly one JSON object,
whose member `type` is exactly `chat` or exactly
`structured_decisions`.

```text
{"type":"chat","messages":[{"key":"…","content":[…]}, …]}
{"type":"structured_decisions","key":"…","content":[…],"questions":[…]}
```

- **`chat`.** Besides `type`, the object has exactly the member
  `messages`: an array of one or more messages, in order, each as
  [Run](../01_Run/#chat) states a message. The array is every chat
  message at the head of what the proxy holds for the agent, in the
  order in which the messages reached the proxy. The proxy sends this
  form only to a loop that chat messages started, or to a run of the
  program's own.
- **`structured_decisions`.** Besides `type`, the object is exactly
  one decision, as
  [Structured Decisions](../04_Structured%20Decisions/#the-decision)
  states it. The proxy sends this form only to a loop that a
  structured decision started.
- **The other kind waits.** The proxy sends no chat message to a loop
  that a structured decision started, and no structured decision to
  any other loop. An item of the other kind waits for the loop to end,
  and everything the proxy holds after it waits with it.
- **One at a time.** The proxy sends at most one `POST /enqueue` at a
  time. It sends the next when the program has answered the one
  before.

## The queue

- **The program keeps a queue.** The program keeps the items it has
  accepted, in the order it accepted them, until the loop takes them.
- **Chat taken as one user turn.** At each point at which the loop
  takes the chat messages queued, it takes every one of them, however
  many requests brought them, as exactly one user turn: the content of
  every message, in order.
- **Each decision taken by itself.** The loop takes each structured
  decision queued as one decision, sends it back, and answers it, each
  under its own key, as
  [Structured Decisions](../04_Structured%20Decisions/#the-loop-a-decision-starts)
  states. The program may answer several decisions at once, and may
  answer them in any order.
- **Reported under their keys.** The program reports each message it
  takes by its parts, each under the message's own `key`, as
  [Chunks](../03_Chunks/#the-user-parts) states.
- **The last look.** When the loop has nothing further to do, it
  looks at the queue once more. Where the queue holds an item, the
  loop takes it and goes on. Where the queue is empty, the program
  closes the loop to further items in the same step, and ends the
  stream. No item is accepted between the look and the close.

## The status

- **`204`.** The item is accepted: it is on the program's queue.
  Every message of the request is delivered. The program answers when
  it holds the item, which is at once, or once it can take the item: a
  program that answers one structured decision at a time answers a
  request that carries a decision once it has answered the decision
  before it. The program does not wait for the loop to take a chat
  message before it answers. While a request is unanswered, the proxy
  sends the program nothing further.
- **`409`.** The loop closed before the item was accepted: its last
  look found the queue empty. The body is exactly `{"kind":"closed"}`.
  This is the only case in which the program answers `409` to this
  request. No message of the request is delivered. The proxy keeps the
  item, at the front of what it holds, and starts the next loop with
  it by a [`POST /run`](../01_Run/).
- **Another status in the range `400` to `499`.** The item is refused:
  the program will not take it. The program decides so before it
  accepts any part of the request, and it accepts none. Every message
  of the request is answered with the error, in the program's words,
  and none is sent again.
- **A status in the range `500` to `599`, any other status, or no
  answer.** The proxy treats the request as it treats a `409`: no
  message is delivered, the proxy keeps the item, and it starts the
  next loop.
- **The loop ends first.** Where the stream of the loop ends while a
  `POST /enqueue` to it is unanswered, the proxy abandons the request
  and treats it as it treats a `409`. The program need not answer a
  request it holds once its loop has ended. The proxy reads no answer
  that the program sends after the end of the stream.
- **All or none.** A `POST /enqueue` is accepted whole or refused
  whole. The program does not accept some of its messages and refuse
  others.

## No message is lost

The rules above have this consequence, which binds the program and
the proxy alike: a chat message or a structured decision that the
provider's server handed the proxy is delivered to the program exactly
once, or is refused by the program in its own words, or is still held
by the proxy. Nothing is dropped because a loop ended while it was on
its way.

The request is stated by `diverge-sdk-rs/src/container_proxy/inside/agent/enqueue/mod.rs`:

```rust
{{ enqueue }}
```

Its body is defined by `diverge-sdk-rs/src/container_proxy/inside/agent/enqueue/request/request.rs`:

```rust
{{ request }}
```

The item it names is defined by `diverge-sdk-rs/src/shared/containers/enqueue/request/item.rs`:

```rust
{{ item }}
```

A message is defined by `diverge-sdk-rs/src/shared/containers/enqueue/request/message.rs`:

```rust
{{ message }}
```
