---
summary: 'The payload of the channel request: the tag byte 5 and the request of the channel.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/mcp/notifications/request/request.rs
---

```text
[5]
```

- **No parameter.** The channel request carries nothing after the
  tag.

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/mcp/notifications/request/request.rs`:

```rust
{{ request }}
```
