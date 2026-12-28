---
summary: 'The channels the client opens on an agent container’s begin scope, by tag: its half of a database connection, the queue, and its half of a civilization connection.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/client/channel_request/frame.rs
---

The client opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides. The payload of the channel request begins with one tag byte designating the channel; the remainder is the channel's request. The client opens no channel on the scope before the `Begun` response. The server serves each as
its section states, and answers a channel request that does not decode
by a channel response finish that no channel response precedes.

| Tag | Channel |
|-----|---------|
| `0` | [postgres](01_Postgres/) |
| `1` | unused |
| `2` | [enqueue](02_Enqueue/) |
| `3` | unused |
| `4` | unused |
| `5` | [civilization](03_Civilization/) |

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
