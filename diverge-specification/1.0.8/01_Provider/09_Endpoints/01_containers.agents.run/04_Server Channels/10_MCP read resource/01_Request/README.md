---
summary: 'The payload of the channel request the server sends: the tag byte 9 and the ask.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/mcp/read_resource/request/request.rs
---

```text
[9][params JSON …]
```

- **The params.** The params of the exchange as JSON, relayed
  verbatim.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/mcp/read_resource/request/request.rs`:

```rust
{{ request }}
```
