---
summary: 'The payload of the channel request: the tag byte 10 and the number of the channel it stops.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/client/channel_request/frame.rs
---

The payload of the channel request is exactly five bytes:

```text
[10][channel: u32, big-endian]
```

- **`channel`.** The number of the channel the cancel stops, as the
  client chose it when it opened that channel.
- **Malformed.** A channel request whose payload is fewer than five
  bytes is answered by a channel response finish that no channel
  response precedes, and the server does nothing else for it. A
  server ignores every byte that follows the fifth.

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
