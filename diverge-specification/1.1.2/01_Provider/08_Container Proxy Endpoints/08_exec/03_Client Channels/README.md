---
summary: 'The one channel the client opens on an exec scope: the cancel, whose channel request carries no tag and no payload, and which the finish of the scope answers.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/exec/client/channel_request/frame.rs
---

The client opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides. An exec defines one channel, and its channel request carries no tag: the payload is empty.

| Tag | Channel |
|-----|---------|
| — | [cancel](01_Cancel/) |

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/exec/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
