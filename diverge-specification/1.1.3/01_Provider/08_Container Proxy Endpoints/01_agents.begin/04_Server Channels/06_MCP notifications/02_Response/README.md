---
summary: 'The sequence of channel responses that answers the channel, what ends it, and what a finish with nothing before it means.'
files:
  mcp_notifications_frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/client/channel_response/mcp_notifications/frame.rs
  response_frame: diverge-sdk-rs/src/shared/mcp/notifications/response/frame.rs
---

```text
[0][notification JSON …]    zero or more
[1][error JSON …]           last
[2]                         one notification that is too large
```

- **The sequence.** Zero or more channel responses whose first byte is
  `0` or `2`, each for one notification, in order. An error, when the
  client sends one, is the last channel response. The channel response
  finish follows the last channel response.
- **A finish with nothing.** A channel response finish that no
  channel response precedes states that the client did not serve the
  ask. The server does not ask again.
- **Too large.** The payload is the byte `2` and nothing else. It
  stands in the place of one notification whose JSON is more than
  67108864 bytes, no part of which is sent. The sequence goes on after
  it. In the place of the error, it states that the error is more than
  67108864 bytes, and the channel response finish follows it.

The channel response is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/client/channel_response/mcp_notifications/frame.rs`:

```rust
{{ mcp_notifications_frame }}
```

and by `diverge-sdk-rs/src/shared/mcp/notifications/response/frame.rs`:

```rust
{{ response_frame }}
```
