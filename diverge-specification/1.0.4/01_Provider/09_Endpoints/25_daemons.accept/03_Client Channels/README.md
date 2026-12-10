---
summary: 'The channels the client opens on the scope, by tag; the server serves each as its section states and answers a channel request it cannot decode by a channel response finish with nothing before it.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/daemons/accept/client/channel_request/frame.rs
---

The acceptor opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides. The payload of the channel
request begins with one tag byte designating the channel; the
remainder is the channel's request. The server serves each as its
section states, and answers a channel request that does not decode by
a channel response finish that no channel response precedes.

| Tag | Channel |
|-----|---------|
| `0` | [connection](01_Connection/) |
| `1` | [cancel](02_Cancel/) |

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/daemons/accept/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
