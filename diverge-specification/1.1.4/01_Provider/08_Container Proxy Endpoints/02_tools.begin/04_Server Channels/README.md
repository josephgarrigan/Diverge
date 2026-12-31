---
summary: 'The channels the server opens on a tool container’s begin scope, by tag: everything the container asks of the world outside it — its database connections, its civilization connections — each relayed by the client to its client as a channel of its own; no tool call outward, since a tool container makes none.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/channel_request/frame.rs
---

The server opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides, when its section states. The payload of the channel request begins with one tag byte designating the channel; the remainder is the channel's request. The server opens no channel on the scope before it has sent the `Begun` response.
The client answers on the channel; what the server does with the
answer, its section states.

| Tag | Channel |
|-----|---------|
| `0` | [postgres](01_Postgres/) |
| `1` | [civilization](02_Civilization/) |

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/channel_request/frame.rs`:

```rust
{{ frame }}
```
