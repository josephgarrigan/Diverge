---
summary: 'The payload of the channel request: the tag byte 10 and the request of the channel.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/fuse_serve/client/channel_request/frame.rs
---

```text
[10]
```

- **No parameter.** The channel request carries nothing after the
  tag. A server ignores every byte that follows the tag.

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/fuse_serve/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
