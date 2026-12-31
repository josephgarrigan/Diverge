---
summary: 'The sequence of channel responses that answers the channel, what ends it, and what a finish with nothing before it means.'
files:
  mcp_notifications_frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/channel_response/mcp_notifications/frame.rs
  response_frame: diverge-sdk-rs/src/shared/mcp/notifications/response/frame.rs
---

```text
[0][notification JSON …]    zero or more
[1][error JSON …]           the client of the container cannot be reached
[2]                         one notification that is too large
```

- **The sequence.** Zero or more channel responses whose first byte is
  `0` or `2`, each for one notification, in order, followed by the
  channel response finish when the client cancels the channel by an
  [mcp-notifications-cancel](../../09_Mcp%20Notifications%20Cancel/);
  or exactly one channel response whose first byte is `1`, sent before
  any notification, followed by the channel response finish. While the
  connection lives, the server sends the channel response finish in
  those two cases and in no other.
- **Lost notifications.** A notification the container's MCP server
  sent while the channel could not keep pace is not sent; the
  sequence does not report the loss.
- **`_meta`.** The server sets nothing under `_meta`. Every member of
  each notification, its `_meta` included, is sent as the container's
  server sent it.
- **Too large.** The payload is the byte `2` and nothing else. It
  stands in the place of one notification whose JSON is more than
  67108864 bytes, no part of which is sent. The sequence goes on after
  it. In the place of the error, it states that the error is more than
  67108864 bytes, and the channel response finish follows it.

The channel response is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/channel_response/mcp_notifications/frame.rs`:

```rust
{{ mcp_notifications_frame }}
```

and by `diverge-sdk-rs/src/shared/mcp/notifications/response/frame.rs`:

```rust
{{ response_frame }}
```
