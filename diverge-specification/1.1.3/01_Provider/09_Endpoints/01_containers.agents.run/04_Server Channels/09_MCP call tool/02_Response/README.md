---
summary: 'The sequence of channel responses the client answers with, what ends it, what a finish with nothing before it means, and what the server does with the answer.'
files:
  frame: diverge-sdk-rs/src/shared/mcp/call_tool/response/frame.rs
---

```text
[0][result JSON …]    the result
[1][error JSON …]     the MCP error
[2]                   the result or the error is too large
```

- **The sequence.** Exactly one channel response followed by the
  channel response finish. The server relays every variant to the
  container as the answer.
- **A finish with nothing.** A channel response finish that no
  channel response precedes states that the client did not serve the
  ask. The server relays that to the proxy as a channel response
  finish that no channel response precedes, and does not ask again.
- **Too large.** The payload is the byte `2` and nothing else. It
  states that the result, or the error, is more than 67108864 bytes as
  JSON. A client that has such an answer sends this channel response,
  or an MCP error that states so, and sends no part of the answer. The
  program of the container is answered with a result whose `isError`
  is `true` in either case.

The channel response is defined by `diverge-sdk-rs/src/shared/mcp/call_tool/response/frame.rs`:

```rust
{{ frame }}
```
