---
summary: 'The payload of the channel request: the tag byte 7 and the request of the channel.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/fuse_serve/client/channel_request/frame.rs
  truncate: diverge-sdk-rs/src/container_proxy/outside/endpoints/fuse/mount/server/channel_request/truncate.rs
---

```text
[7][size: u64, big-endian][path …]
```

- **The form.** The bytes after the tag are exactly the bytes after
  the tag of the [FUSE truncate](../../../../../08_Container%20Proxy%20Endpoints/03_fuse.mount/03_Server%20Channels/08_FUSE%20truncate/01_Request/) ask on a
  mount scope, and mean the same; that page states every field. The
  path is UTF-8, `/`-separated, with no leading `/`; empty is the
  root of the served subtree.
- **Malformed.** A channel request whose payload does not decode as
  stated is answered by a channel response finish that no channel
  response precedes, and the server does nothing else for it.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/fuse_serve/client/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/container_proxy/outside/endpoints/fuse/mount/server/channel_request/truncate.rs`:

```rust
{{ truncate }}
```
