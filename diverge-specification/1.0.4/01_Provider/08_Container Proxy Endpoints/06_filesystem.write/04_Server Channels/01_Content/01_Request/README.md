---
summary: 'The payload of the channel request is empty; the channel carries no tag.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/write/server/channel_request/frame.rs
---

```text
[]
```

- **No parameter.** The channel request carries nothing. Which write
  the content is for, the scope states.

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/write/server/channel_request/frame.rs`:

```rust
{{ frame }}
```
