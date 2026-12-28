---
summary: 'POST /enqueue hands a running loop further chat messages: its body is one JSON object of one member, messages; the program answers at once with 204, the messages accepted; with 409 and the body {"kind":"closed"}, the loop having ended; or with another 4xx, the messages refused.'
files:
  enqueue: diverge-sdk-rs/src/container_proxy/inside/agent/enqueue/mod.rs
  request: diverge-sdk-rs/src/container_proxy/inside/agent/enqueue/request/request.rs
  message: diverge-sdk-rs/src/shared/containers/enqueue/request/message.rs
---

`POST /enqueue` hands chat messages to a [loop](../#the-loop) that is
running. The proxy sends it while a loop that chat messages started,
or a [run of the program's own](../01_Run/#a-run-of-the-programs-own),
runs and the proxy holds a message for the agent. The program answers at once.
This section states the request, the queue the program keeps, and
what each status means.

## The request

The proxy sends `POST /enqueue` with the header
`Content-Type: application/json`. The body is exactly one JSON object
of exactly one member.

```text
{"messages":[{"key":"…","content":[…]}, …]}
```

- **`messages`.** An array of one or more messages, in order, each as
  [Run](../01_Run/#chat) states a message. The array is every message
  the proxy holds for the agent, in the order in which the messages
  reached the proxy.
- **One at a time.** The proxy sends at most one `POST /enqueue` at a
  time. It sends the next when the program has answered the one
  before.
- **Never a structured decision.** No `POST /enqueue` carries a
  structured decision, and the proxy sends none while a loop that a
  structured decision started runs.

## The queue

- **The program keeps a queue.** The program keeps the messages it
  has accepted, in the order it accepted them, until the loop takes
  them.
- **Taken as one user turn.** At each point at which the loop takes
  what is queued, it takes everything queued, however many requests
  brought it, as exactly one user turn: the content of every message,
  in order.
- **Reported under their keys.** The program reports each message it
  takes by its parts, each under the message's own `key`, as
  [Chunks](../03_Chunks/#the-user-parts) states.
- **The last look.** When the loop has nothing further to do, it
  looks at the queue once more. Where the queue holds a message, the
  loop takes it and goes on. Where the queue is empty, the program
  closes the loop to further messages in the same step, and ends the
  stream. No message is accepted between the look and the close.

## The status

- **`204`.** The messages are accepted: they are on the program's
  queue. Every message of the request is delivered. The program
  answers so at once, and does not wait for the loop to take them.
- **`409`.** The loop closed before the messages were accepted: its
  last look found the queue empty. The body is exactly
  `{"kind":"closed"}`. This is the only case in which the program
  answers `409` to this request. No message of the request is
  delivered. The proxy keeps every one of them, at the front of what
  it holds, and starts the next loop with them by a
  [`POST /run`](../01_Run/).
- **Another status in the range `400` to `499`.** The messages are
  refused: the program will not take them. The program decides so
  before it accepts any message of the request, and it accepts none.
  Every message of the request is answered with the error, in the
  program's words, and none is sent again.
- **A status in the range `500` to `599`, any other status, or no
  answer.** The proxy treats the request as it treats a `409`: no
  message is delivered, the proxy keeps every one, and they start the
  next loop.
- **All or none.** A `POST /enqueue` is accepted whole or refused
  whole. The program does not accept some of its messages and refuse
  others.

## No message is lost

The rules above have this consequence, which binds the program and
the proxy alike: a message the provider's server handed the proxy is
delivered to the program exactly once, or is refused by the program
in its own words, or is still held by the proxy. No message is
dropped because a loop ended while it was on its way.

The request is stated by `diverge-sdk-rs/src/container_proxy/inside/agent/enqueue/mod.rs`:

```rust
{{ enqueue }}
```

Its body is defined by `diverge-sdk-rs/src/container_proxy/inside/agent/enqueue/request/request.rs`:

```rust
{{ request }}
```

A message is defined by `diverge-sdk-rs/src/shared/containers/enqueue/request/message.rs`:

```rust
{{ message }}
```
