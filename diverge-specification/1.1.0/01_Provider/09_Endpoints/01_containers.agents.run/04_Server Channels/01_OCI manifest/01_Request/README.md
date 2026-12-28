---
summary: 'The payload of the channel request the server sends: the tag byte 0 and the ask.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/containers/oci/manifest/request/request.rs
---

```text
[0][request JSON …]
```

- **`digest`.** The manifest digest, `<algorithm>:<hex>`.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/oci/manifest/request/request.rs`:

```rust
{{ request }}
```
