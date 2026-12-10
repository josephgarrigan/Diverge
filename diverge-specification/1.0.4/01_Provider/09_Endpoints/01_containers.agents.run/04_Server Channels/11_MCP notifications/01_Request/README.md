---
summary: 'The payload of the channel request the server sends: the tag byte 10 and the ask.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/mcp/notifications/request/request.rs
---

```text
[10]
```

- **No parameter.** The channel request carries nothing after the
  tag.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/mcp/notifications/request/request.rs`:

```rust
{{ request }}
```
