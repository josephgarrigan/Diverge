---
summary: 'The sequence of channel responses the server sends, what ends it, and what a finish with nothing before it means.'
files:
  frame: diverge-sdk-rs/src/shared/mcp/list_resources/response/frame.rs
---

```text
[0][result JSON …]    the result
[1][error JSON …]     the MCP error
[2]                   the result or the error is too large
```

- **The sequence.** Exactly one channel response, relayed as the
  proxy sent it, followed by the channel response finish. A channel
  response finish that no channel response precedes states that the
  proxy did not carry the exchange.
- **Too large.** The payload is the byte `2` and nothing else. It
  states that the container's server answered with a result, or an
  error, whose JSON is more than 67108864 bytes. The proxy sent no
  part of it.

The channel response is defined by `diverge-sdk-rs/src/shared/mcp/list_resources/response/frame.rs`:

```rust
{{ frame }}
```
