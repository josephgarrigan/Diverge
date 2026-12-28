---
summary: 'An agent container’s program asks the proxy for a run of its own by POST /autonomous at http://127.0.0.1:80/autonomous, with no body; the proxy answers 204 and starts a loop by POST /run with the body {"type":"autonomous"}, at once when no loop runs and after the running loop ends otherwise, one loop however many times the program asks before it begins; the proxy of a tool container answers 404.'
files:
  autonomous: diverge-sdk-rs/src/container_proxy/inside/autonomous.rs
  request: diverge-sdk-rs/src/container_proxy/inside/agent/run/request/request.rs
---

An agent's program asks for a run of its own by sending
`POST /autonomous` to the proxy. The proxy answers at once, and starts
a [loop](../#the-loop) on nothing the program was given, by a
[`POST /run`](../01_Run/#a-run-of-the-programs-own) whose body is
exactly `{"type":"autonomous"}`. The proxy starts the loop, and its
stream is relayed as the stream of every loop is. This section states
the request, the answer, and when the loop begins.

## The request

- **The address.** The program sends the request to
  `http://127.0.0.1:80/autonomous`, on the loopback of the container,
  as [Proxy](../../05_Proxy/) states.
- **The method.** The method is `POST`.
- **No body.** The request carries no body. The proxy reads none.
- **An agent's alone.** Only the program of an agent container sends
  the request.

## The answer

- **`204`.** The proxy answers `204` with no body to the program of an
  agent container. The answer states that a loop of the program's own
  will begin, as [When the loop begins](#when-the-loop-begins) states.
  The answer precedes the loop, and does not wait for it.
- **`404`.** The proxy answers `404` to the program of a tool
  container. A tool container runs no loop, and no loop begins.
- **Before the container has begun.** A request the program sends
  before the proxy has told the provider's server that the container
  has begun is held until it has, as every connection to the proxy is
  held, and is then answered as this section states.

## When the loop begins

1. **No loop runs.** Where no loop runs and the proxy holds no
   structured decision, the proxy sends the `POST /run` at once.
2. **A loop runs.** Where a loop runs, the proxy sends the `POST /run`
   after the stream of that loop ends, as rule 1 states of a proxy at
   which no loop runs.
3. **One loop for every ask before it.** Every request the program
   sends before the loop it asked for begins asks for that one loop.
   The proxy starts one loop for all of them, not one loop for each.
   A request sent after that loop has begun asks for one loop more.
4. **A structured decision goes first.** Where no loop runs, the proxy
   holds a [structured decision](../04_Structured%20Decisions/), and
   the program has asked for a run of its own, the proxy starts the
   loop on the decision first. The loop of the program's own begins
   after that loop ends.

## The loop

- **Active and inactive.** The agent is active from the `2xx` that
  answers the `POST /run`, before the first chunk of the loop, and
  inactive from the end of its stream, after the last chunk, as for
  every loop.
- **Messages join it.** Chat messages that reach the proxy while the
  loop runs are handed to it by [`POST /enqueue`](../02_Enqueue/), as
  they are to a loop that chat messages started.
- **A decision waits for it.** A structured decision that reaches the
  proxy while the loop runs waits for the loop to end, as it waits
  for every loop that a structured decision did not start.
- **A refusal.** A program that answers the `POST /run` with a status
  outside the range `200` to `299` has run no loop, as
  [Run](../01_Run/#the-status) states.

The request is stated by `diverge-sdk-rs/src/container_proxy/inside/autonomous.rs`:

```rust
{{ autonomous }}
```

The body of the `POST /run` it leads to is defined by `diverge-sdk-rs/src/container_proxy/inside/agent/run/request/request.rs`:

```rust
{{ request }}
```
