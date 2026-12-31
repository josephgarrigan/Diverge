---
summary: 'The sequence of channel responses that answers the channel, what ends it, and what a finish with nothing before it means.'
files:
  mcp_call_tool_frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/client/channel_response/mcp_call_tool/frame.rs
  response_frame: diverge-sdk-rs/src/shared/mcp/call_tool/response/frame.rs
---

```text
[0][result JSON …]    the result of the method
[1][error JSON …]     the MCP error
[2]                   the result or the error is too large
```

- **The sequence.** Exactly one channel response, the result, the
  error or the byte `2`, followed by the channel response finish.
- **A finish with nothing.** A channel response finish that no
  channel response precedes states that the client did not serve the
  ask. The server does not ask again.
- **Too large.** The payload is the byte `2` and nothing else. It
  states that the result, or the error, is more than 67108864 bytes as
  JSON. A client that has such an answer sends this channel response,
  or an MCP error that states so, and sends no part of the answer. The
  program of the container is answered with a result whose `isError`
  is `true` in either case.

The channel response is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/client/channel_response/mcp_call_tool/frame.rs`:

```rust
{{ mcp_call_tool_frame }}
```

and by `diverge-sdk-rs/src/shared/mcp/call_tool/response/frame.rs`:

```rust
{{ response_frame }}
```
