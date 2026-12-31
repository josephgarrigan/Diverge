---
summary: 'The payload of the channel request: the tag byte 3 and the request of the channel.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/mcp/call_tool/request/request.rs
---

```text
[3][params JSON …]
```

- **The params.** The params of the MCP method `tools/call`, as JSON,
  as the program sent them.
- **`_meta`.** The server sets nothing under `_meta` except a
  `progressToken` in place of the program's. Every other member of
  `_meta`, and every other member of the params, is sent as the
  program sent it.
- **The progress token.** The server replaces a `progressToken` that
  the program sent with one that no other request in flight on the
  connection carries. A progress notification with that token reaches
  the program with the program's own token in its place. A request
  that the program sent with no `progressToken` is sent with none.

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/mcp/call_tool/request/request.rs`:

```rust
{{ request }}
```
