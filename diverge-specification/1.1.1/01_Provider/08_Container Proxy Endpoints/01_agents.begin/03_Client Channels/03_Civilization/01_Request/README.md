---
summary: 'The payload of the channel request: the tag byte 5 and the request of the channel.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/client/channel_request/frame.rs
  civilization: diverge-sdk-rs/src/shared/containers/civilization/request/civilization.rs
---

```text
[5][connection_id: u32, big-endian]
```

- **`connection_id`.** The id the server announced on its own civilization
  channel, as four bytes, big-endian.
- **Malformed.** A channel request whose payload is not exactly four
  bytes after the tag is answered by a channel response finish that
  no channel response precedes, and the server does nothing else for
  it.

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/client/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/civilization/request/civilization.rs`:

```rust
{{ civilization }}
```
