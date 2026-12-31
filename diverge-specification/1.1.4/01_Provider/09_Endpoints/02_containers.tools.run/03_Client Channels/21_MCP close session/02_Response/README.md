---
summary: 'The sequence of channel responses the server sends, what ends it, and what a finish with nothing before it means.'
files:
  frame: diverge-sdk-rs/src/shared/mcp/close_session/response/frame.rs
---

```text
[0]                   closed
[1][error JSON …]     the MCP error
[2]                   the error is too large
```

- **Closed.** The payload is exactly the byte `0`, and nothing follows
  it.
- **The error.** The payload is the byte `1`, followed by the error as
  JSON.
- **The sequence.** Exactly one channel response, relayed as the
  proxy sent it, followed by the channel response finish. A channel
  response finish that no channel response precedes states that the
  proxy did not carry the close.
- **Too large.** The payload is the byte `2` and nothing else, in the
  place of an error whose JSON is more than 67108864 bytes.

The channel response is defined by `diverge-sdk-rs/src/shared/mcp/close_session/response/frame.rs`:

```rust
{{ frame }}
```
