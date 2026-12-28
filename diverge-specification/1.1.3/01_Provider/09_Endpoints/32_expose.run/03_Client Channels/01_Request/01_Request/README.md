---
summary: 'The payload of the channel request: the tag byte 0 and the request id, four bytes.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/expose/run/client/channel_request/frame.rs
---

```text
[0][request_id: u32, big-endian]
```

- **`request_id`.** The id the server sent on its own request
  channel, as four bytes, big-endian.
- **Malformed.** A channel request whose payload is not exactly four
  bytes after the tag is answered by a channel response finish that
  no channel response precedes, and the server does nothing else for
  it.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/expose/run/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
