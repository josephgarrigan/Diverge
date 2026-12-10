---
summary: 'The payload of the channel request: the tag byte 0 and nothing more.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/write/client/channel_request/frame.rs
---

The payload of the channel request is exactly one byte:

```text
[0]
```

- **No parameter.** The channel request carries nothing after the
  tag. A server ignores every byte that follows the tag.

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/write/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
