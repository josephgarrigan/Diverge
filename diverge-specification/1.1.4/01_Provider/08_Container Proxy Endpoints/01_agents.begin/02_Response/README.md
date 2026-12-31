---
summary: 'The server sends Begun once, or an error and the finish; after Begun it sends Active before each loop, every chunk of that loop as a response, and Inactive after it, and the finish when the server ends.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/response/frame.rs
---

```text
[0]                         begun: the container holds its arguments
[1][error JSON …]           not begun: the connection had begun, or the arguments were refused
[2][chunk JSON …]           one chunk of the conversation
[3]                         active: a loop began
[4]                         inactive: that loop ended
[5]                         too large: one chunk, or the error, is not sent
```

- **The sequence.** Exactly one response whose first byte is `0`,
  followed by zero or more loops, followed by the response finish when
  the server ends; or exactly one response whose first byte is `1` or
  `5`, followed by the response finish. A loop is exactly one response
  whose payload is the byte `3` and nothing else, followed by zero or
  more responses whose first byte is `2` or `5`, in the order the
  container produced them, followed by exactly one response whose
  payload is the byte `4` and nothing else. The server sends no
  response whose first byte is `1` after `Begun`, and no response
  whose first byte is `2`, `3` or `4` before `Begun`, none whose first
  byte is `2` outside a loop, none whose first byte is `5` after
  `Begun` and outside a loop, and none after the finish.
- **Active and inactive.** The server sends the byte `3` when the
  agent's server answers the loop's `POST /run` with `2xx`, before
  the first chunk of that loop, and the byte `4` when the event
  stream of that answer ends, after the last chunk of that loop,
  whether the stream ended cleanly or by failing. The server
  produces both itself and relays neither from the agent's server:
  every event of the agent's server is sent under the byte `2`, so
  no event is read as either. Neither byte carries anything after it.
  The server sends no byte `3` while a loop is open, and no byte `4`
  while none is.
- **Begun.** The payload is the byte `0` and nothing else. The server
  sends it when the container's program has accepted its registration.
- **The chunk.** The bytes after the byte `2` are one chunk as the
  [containers.agents.run response](../../../09_Endpoints/01_containers.agents.run/02_Response/)
  defines it, as JSON, which the server sends as the agent's server
  produced it. The first chunks of a loop are the
  user parts of the message it started on — one chunk per content
  block, each carrying the message's `key` — or of every message it
  started on, in the order sent. A loop that the program asked for
  itself, by
  [`POST /autonomous`](../../../../02_Images/06_Agent/06_Autonomous/),
  started on no message, and no user part begins it.
- **`_meta`.** The server sets nothing under `_meta`. Every member of
  `_meta`, and every other member of the chunk, is sent as the
  agent's server produced it.
- **The error.** After the byte `1`, exactly one JSON value in the
  form defined on the [images.list response](../../../09_Endpoints/15_images.list/02_Response/)
  page. Refused arguments carry the container's own words. The
  finish follows the error.
- **Too large.** The payload is the byte `5` and nothing else. After
  `Begun`, it stands in the place of exactly one chunk of more than
  67108864 bytes. No part of the chunk is sent, and the loop goes on.
  Before `Begun`, it stands in the place of the error, where the error
  is more than 67108864 bytes. The connection has not begun, and the
  finish follows it.
- **A finish with nothing.** A response finish that no response
  precedes states that the server could not read the request.

The response is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/response/frame.rs`:

```rust
{{ frame }}
```
