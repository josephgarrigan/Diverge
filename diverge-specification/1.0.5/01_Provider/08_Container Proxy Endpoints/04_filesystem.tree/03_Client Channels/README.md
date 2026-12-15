---
summary: 'The one channel the client opens on a tree scope: the cancel, whose channel request carries no tag and no payload, and which the finish of the scope answers.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/tree/client/channel_request/frame.rs
---

The client opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides. A tree defines one channel, and its channel request carries no tag: the payload is empty. The server serves each as
its section states, and answers a channel request that does not decode
by a channel response finish that no channel response precedes.

| Tag | Channel |
|-----|---------|
| — | [cancel](01_Cancel/) |

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/tree/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
