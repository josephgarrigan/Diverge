---
summary: 'The sequence of channel responses that answers the channel, what ends it, and what a finish with nothing before it means.'
files:
  mcp_list_resources_frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/channel_response/mcp_list_resources/frame.rs
  response_frame: diverge-sdk-rs/src/shared/mcp/list_resources/response/frame.rs
---

```text
[0][result JSON …]    the result of the method
[1][error JSON …]     the MCP error
[2]                   the result or the error is too large
```

- **The sequence.** Exactly one channel response, the result, the
  error or the byte `2`, followed by the channel response finish. A
  channel response finish that no channel response precedes states
  that the server did not serve the exchange.
- **`_meta`.** The server sets nothing under `_meta`, on the result or
  on any resource of it. Every member of `_meta`, and every other
  member of the result, is sent as the container's server sent it.
  The error is sent as the container's server sent it.
- **Too large.** The payload is the byte `2` and nothing else. The
  server sends it in the place of a result, or of an error, whose JSON
  is more than 67108864 bytes. It sends no part of the result or of
  the error.

The channel response is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/channel_response/mcp_list_resources/frame.rs`:

```rust
{{ mcp_list_resources_frame }}
```

and by `diverge-sdk-rs/src/shared/mcp/list_resources/response/frame.rs`:

```rust
{{ response_frame }}
```
