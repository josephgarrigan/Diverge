---
summary: 'The payload of the channel request: the tag byte 15 and what follows it.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/client/channel_request/frame.rs
  session: diverge-sdk-rs/src/shared/containers/terminal/session.rs
---

The payload of the channel request is the tag byte followed by the
request, read as [Notation](../../../../#notation) provides:

```text
[15][resize JSON …]
```

- **`id`.** The id that [terminal-open](../../10_Terminal%20Open/) answered.
- **`cols`, `rows`.** The terminal's new size, as the proxy's
  [terminal request](../../../../../08_Container%20Proxy%20Endpoints/09_terminal/01_Request/) states them.
- **Malformed.** A channel request whose payload does not decode as
  stated is answered by a channel response finish that no channel
  response precedes, and the server does nothing else for it.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/client/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/terminal/session.rs`:

```rust
{{ session }}
```
