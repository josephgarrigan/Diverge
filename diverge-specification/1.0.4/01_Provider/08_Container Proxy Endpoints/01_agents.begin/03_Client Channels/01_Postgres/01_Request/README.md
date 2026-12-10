---
summary: 'The payload of the channel request: the tag byte 0 and the request of the channel.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/client/channel_request/frame.rs
  postgres: diverge-sdk-rs/src/shared/containers/postgres/request/postgres.rs
---

```text
[0][connection_id: u32, big-endian]
```

- **`connection_id`.** The id the server announced on its own postgres
  channel, as four bytes, big-endian.
- **Malformed.** A channel request whose payload does not decode as
  stated is answered by a channel response finish that no channel
  response precedes, and the server does nothing else for it.

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/client/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/postgres/request/postgres.rs`:

```rust
{{ postgres }}
```
