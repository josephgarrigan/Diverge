---
summary: 'The server sends Begun once, carrying the dependencies and the permissions the container declared, or an error and the finish; after Begun it sends Active before each loop, every chunk of that loop as a response, and Inactive after it, and the finish when the server ends.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/response/frame.rs
  registered: diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/response/registered.rs
---

```text
[0][registration JSON …]    begun: the container holds its arguments, and these are its dependencies and its permissions
[1][error JSON …]           not begun: the connection had begun, or the arguments were refused
[2][chunk JSON …]           one chunk of the conversation
[3]                         active: a loop began
[4]                         inactive: that loop ended
```

- **The sequence.** Exactly one response whose first byte is `0`,
  followed by zero or more loops, followed by the response finish
  when the server ends; or exactly one response whose first byte is
  `1`, followed by the response finish. A loop is exactly one
  response whose payload is the byte `3` and nothing else, followed
  by zero or more responses whose first byte is `2`, in the order the
  container produced them, followed by exactly one response whose
  payload is the byte `4` and nothing else. The server sends no
  response whose first byte is `1` after `Begun`, and no response whose first
  byte is `2`, `3` or `4` before `Begun`, none whose first byte is
  `2` outside a loop, and none after the finish.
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
- **The registration.** The bytes after the byte `0` are a JSON
  object of exactly two members, each absent when empty.
  `dependencies` is an
  array of the dependency tool templates the container's program
  answered its registration with, each as the
  [registration](../../../09_Endpoints/01_containers.agents.run/04_Server%20Channels/04_Registration/)
  channel of the run defines one, in the order the program declared
  them. `permissions` is an array of grants, in the order the program
  declared them, in the form the
  [registration request](../../../09_Endpoints/02_containers.tools.run/04_Server%20Channels/16_Registration/01_Request/)
  of a tools run states. The server sends both exactly as
  the program produced them and reads none of either.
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
  form defined on the [volumes.list response](../../../09_Endpoints/04_volumes.list/02_Response/)
  page. Refused arguments carry the container's own words. The
  finish follows the error.
- **A finish with nothing.** A response finish that no response
  precedes states that the server could not read the request.

The response is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/response/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/response/registered.rs`:

```rust
{{ registered }}
```
