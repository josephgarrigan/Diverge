---
summary: 'The payload of the channel request the client sends: the tag byte 0 and the ask.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/images/read/client/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/containers/oci/manifest/request/request.rs
---

```text
[0][request JSON …]
```

- **`digest`.** The manifest digest, `<algorithm>:<hex>`.
- **Malformed.** A channel request whose payload does not decode as
  stated is answered by a channel response finish that no channel
  response precedes.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/images/read/client/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/oci/manifest/request/request.rs`:

```rust
{{ request }}
```
