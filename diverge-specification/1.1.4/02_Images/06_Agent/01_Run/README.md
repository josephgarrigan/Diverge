---
summary: 'POST /run starts exactly one loop: its body is one JSON object whose type is chat, with one or more messages, structured_decisions, with exactly one decision, or autonomous, with no other member, a run the program asked for itself; the program answers 2xx as text/event-stream, the data of every event exactly one chunk and the end of the stream the end of the loop, or refuses with a status that is not 2xx.'
files:
  run: diverge-sdk-rs/src/container_proxy/inside/agent/run/mod.rs
  request: diverge-sdk-rs/src/container_proxy/inside/agent/run/request/request.rs
  item: diverge-sdk-rs/src/shared/containers/enqueue/request/item.rs
  message: diverge-sdk-rs/src/shared/containers/enqueue/request/message.rs
---

`POST /run` starts exactly one [loop](../#the-loop). The proxy sends
it when the program has accepted its registration, no loop runs, and
the proxy holds something for the agent or the program has asked for
a run of its own. The program answers with the
loop itself, as a stream, or refuses. This section states the
request, the answer, and what each status means.

## The request

The proxy sends `POST /run` with the header
`Content-Type: application/json`. The body is exactly one JSON object
whose member `type` is exactly `chat`, exactly `structured_decisions`
or exactly `autonomous`.

### Chat

```text
{"type":"chat","messages":[{"key":"…","content":[…]}, …]}
```

- **`messages`.** An array of one or more messages, in order. The
  array is every message the proxy holds for the agent, in the order
  in which the messages reached the proxy.
- **A message.** An object of exactly two members. `key` is a string.
  `content` is an array of MCP content blocks, in order.
- **`key`.** The caller's handle on the message. It is not unique:
  two messages may carry the same `key`. The proxy does not read it.
  The program states it again on every chunk that reports the
  message, as [Chunks](../03_Chunks/#the-user-parts) states.
- **The size of the array.** Each request of the caller that brought
  messages is at most 67108864 bytes. The array joins the messages of
  every such request that waits, and has no limit of its own.
- **One user turn.** The program takes all the messages of the
  request as exactly one user turn: the content of every message, in
  the order of the array.

### A structured decision

```text
{"type":"structured_decisions","key":"…","content":[…],"questions":[…]}
```

- **Exactly one.** The body carries exactly one decision, and no
  message. [Structured Decisions](../04_Structured%20Decisions/)
  states its members and its answer.
- **Decisions join it.** Further structured decisions that reach the
  proxy while the loop runs are handed to it by
  [`POST /enqueue`](../02_Enqueue/), one decision to each request. No
  chat message joins it.

### A run of the program's own

```text
{"type":"autonomous"}
```

- **Nothing given.** The body is exactly `{"type":"autonomous"}`. It
  carries no message and no decision, and has no member besides
  `type`.
- **Asked for by the program.** The proxy sends this body only
  because the program asked for a run of its own, as
  [Autonomous](../06_Autonomous/) states. A program that has not asked
  is sent none.
- **The program's own work.** The loop works from what the program
  itself holds. The program reports what the loop does as chunks, as
  in any other loop, and ends the stream when the loop has nothing
  further to do.
- **Messages join it.** Chat messages that reach the proxy while the
  loop runs are handed to it by [`POST /enqueue`](../02_Enqueue/), as
  they are to a loop that chat messages started.

## The answer

The program answers a `POST /run` it accepts with a status in the
range `200` to `299` and a body that is a stream of server-sent
events, of the media type `text/event-stream`.

- **Every event is one chunk.** The data of every event is exactly
  one [chunk](../03_Chunks/), as JSON. The proxy reads the data of an
  event and no other field of it.
- **Chunks and nothing else.** The stream carries no event that is
  not a chunk. It carries no event that reports an error of the
  stream.
- **The first chunks.** The first chunks of the stream report what
  the request carried: for chat, the parts of each message, in order,
  each under its message's `key`; for a structured decision, the
  decision, as one chunk. The program sends them before any other
  chunk. A run of the program's own carried nothing, and no chunk
  reports it. What a `POST /enqueue` hands the loop later is reported
  when the loop takes it.
- **The end of the stream is the end of the loop.** The program ends
  the stream when the loop has ended, and not before. The proxy
  reports the loop as ended when the stream ends, however it ends.
- **A chunk that is too large.** A chunk of more than 67108864 bytes
  is not relayed. The proxy reports in its place that a chunk was too
  large, and relays the chunks after it.
- **Relayed verbatim.** The proxy relays the data of each event to
  the provider's server as the program wrote it, in the order the
  program wrote it, and sets nothing in it.
- **When the program answers.** The program sends the status and the
  first chunks once it has taken what the request carried, as
  [Delivery](../#delivery) states.

## The status

- **`2xx`.** A loop has begun. Everything the request carried is
  delivered. A run of the program's own carried nothing to deliver.
- **Any other status.** No loop ran. The answer is a refusal, as
  [A refusal](../../04_Program/#a-refusal) states, and everything the
  request carried is answered with the error, in the program's
  words. Nothing the request carried is delivered, and none of it is
  sent again.
- **Before the registration.** A program that has accepted no
  registration refuses with a body exactly
  `{"kind":"unregistered"}`.
- **While a loop runs.** A program in which a loop runs refuses.
- **What the program will not take.** A program that will not take
  what the request carries refuses with a status in the range `400`
  to `499`: a content block of a kind it does not take, or a
  structured decision where its document states
  `structured_decisions` as `false`.

## A failure after the stream has begun

- **The status is given once.** Once the program has sent a `2xx`,
  nothing that fails afterwards changes it.
- **A failure is a chunk.** A loop that fails after its stream has
  begun says so in a
  [notification chunk](../03_Chunks/#the-run) whose `is_fatal` is
  `true`, and then ends the stream. That chunk is part of the output
  of the loop.
- **The first item decides.** What fails before the program sends
  its status is a refusal. What fails after is a chunk.
- **A stream that breaks off.** A stream that ends without the
  program having ended it is, to the proxy, a stream that ended. The
  proxy reports the loop as ended and reports nothing of how.

The request is stated by `diverge-sdk-rs/src/container_proxy/inside/agent/run/mod.rs`:

```rust
{{ run }}
```

Its body is defined by `diverge-sdk-rs/src/container_proxy/inside/agent/run/request/request.rs`:

```rust
{{ request }}
```

by `diverge-sdk-rs/src/shared/containers/enqueue/request/item.rs`:

```rust
{{ item }}
```

and by `diverge-sdk-rs/src/shared/containers/enqueue/request/message.rs`:

```rust
{{ message }}
```
