---
summary: 'The one channel the server opens on a write scope: the content, whose channel request carries no tag and no payload, and on which the client sends the bytes of the file.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/write/server/channel_request/frame.rs
---

The server opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides, when its section states. A write defines one channel, and its channel request carries no tag: the payload is empty.
The client answers on the channel; what the server does with the
answer, its section states.

| Tag | Channel |
|-----|---------|
| — | [content](01_Content/) |

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/write/server/channel_request/frame.rs`:

```rust
{{ frame }}
```
