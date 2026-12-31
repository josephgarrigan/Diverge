---
summary: 'The sequence of channel responses the server sends, what ends it, and what a finish with nothing before it means.'
files:
  frame: diverge-sdk-rs/src/shared/mcp/notifications/response/frame.rs
---

```text
[0][notification JSON …]    zero or more
[1][error JSON …]           last, when the server could not be reached
[2]                         one notification that is too large
```

- **The sequence.** Zero or more channel responses whose first byte is
  `0` or `2`, each for one notification as the proxy sent it, in
  order. An error, when the server sends one, is the last channel
  response. The channel response finish follows the last channel
  response, when the proxy finishes its channel. A channel response
  finish that no channel response precedes states that the proxy did
  not serve the subscription.
- **Too large.** The payload is the byte `2` and nothing else. It
  stands in the place of one notification whose JSON is more than
  67108864 bytes, no part of which is sent. The sequence goes on after
  it. In the place of the error, it states that the error is more than
  67108864 bytes, and the channel response finish follows it.

The channel response is defined by `diverge-sdk-rs/src/shared/mcp/notifications/response/frame.rs`:

```rust
{{ frame }}
```
