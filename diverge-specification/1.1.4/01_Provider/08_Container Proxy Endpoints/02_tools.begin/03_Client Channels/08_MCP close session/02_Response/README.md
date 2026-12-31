---
summary: 'The sequence of channel responses that answers the channel, what ends it, and what a finish with nothing before it means.'
files:
  mcp_close_session_frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/channel_response/mcp_close_session/frame.rs
  response_frame: diverge-sdk-rs/src/shared/mcp/close_session/response/frame.rs
---

```text
[0]                   closed
```

- **Closed.** The payload is exactly the byte `0`, and nothing follows
  it. The server sends it once the session is removed, and for a
  caller with no session open.
- **The sequence.** Exactly one channel response, closed, followed by
  the channel response finish. A channel response finish that no
  channel response precedes states that the server did not serve the
  close.
- **The error.** The frame defines the byte `1`, followed by an MCP
  error as JSON, and the byte `2`, which stands in the place of an
  error of more than 67108864 bytes. The server sends neither on this
  channel.

The channel response is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/channel_response/mcp_close_session/frame.rs`:

```rust
{{ mcp_close_session_frame }}
```

and by `diverge-sdk-rs/src/shared/mcp/close_session/response/frame.rs`:

```rust
{{ response_frame }}
```
