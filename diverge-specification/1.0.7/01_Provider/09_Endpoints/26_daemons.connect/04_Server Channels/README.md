---
summary: 'The one channel the server opens on the scope: the frames channel, on which the connector answers with everything it sends to the acceptor.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/daemons/connect/server/channel_request/frame.rs
---

The server opens exactly one kind of channel on a connect scope. Its
channel request carries no tag and no payload.

| Tag | Channel |
|-----|---------|
| — | [frames](01_Frames/) |

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/daemons/connect/server/channel_request/frame.rs`:

```rust
{{ frame }}
```
