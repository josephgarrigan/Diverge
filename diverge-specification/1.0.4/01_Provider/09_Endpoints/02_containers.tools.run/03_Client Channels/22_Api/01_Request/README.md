---
summary: 'The payload of the channel request: the tag byte 23, the write id and the request''s head.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/tools/run/client/channel_request/frame.rs
  api_request: diverge-sdk-rs/src/shared/containers/api/request.rs
  frontend_request: diverge-sdk-rs/src/shared/containers/frontend/request.rs
---

The payload of the channel request is the tag byte followed by the
request as JSON, read as [Notation](../../../../#notation) provides:

```text
[23][request JSON …]
```

- **`write_id`.** A `u32` the client chose. The server quotes it in
  the [write-bytes](../../../04_Server%20Channels/04_Write%20bytes/) channel it opens for the body.
- **`method`, `path`, `headers`.** The request's head, as the proxy's
  [API request](../../../../../08_Container%20Proxy%20Endpoints/11_api/01_Request/) states them, the path rule included.
- **Malformed.** A channel request whose payload does not decode as
  stated is answered by a channel response finish that no channel
  response precedes, and the server does nothing else for it.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/tools/run/client/channel_request/frame.rs`:

```rust
{{ frame }}
```

by `diverge-sdk-rs/src/shared/containers/api/request.rs`:

```rust
{{ api_request }}
```

and by `diverge-sdk-rs/src/shared/containers/frontend/request.rs`, whose request an API request is:

```rust
{{ frontend_request }}
```
