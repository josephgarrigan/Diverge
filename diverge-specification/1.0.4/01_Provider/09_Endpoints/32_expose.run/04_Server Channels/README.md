---
summary: 'The one channel the server opens on the scope: its half of each HTTP request it forwards to the client, carrying an id the server minted and the request’s head.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/expose/run/server/channel_request/frame.rs
---

The server opens exactly one kind of channel on an expose run scope,
once for each HTTP request it forwards.
Its channel request carries no tag: the payload is the request
itself, as JSON.

| Tag | Channel |
|-----|---------|
| — | [request](01_Request/) |

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/expose/run/server/channel_request/frame.rs`:

```rust
{{ frame }}
```
