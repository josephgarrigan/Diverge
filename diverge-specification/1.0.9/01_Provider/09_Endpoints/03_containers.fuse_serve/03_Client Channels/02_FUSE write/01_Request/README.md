---
summary: 'The payload of the channel request: the tag byte 1 and the request of the channel.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/fuse_serve/client/channel_request/frame.rs
  write: diverge-sdk-rs/src/container_proxy/outside/endpoints/fuse/mount/server/channel_request/write.rs
---

```text
[1][path_len: u16, big-endian][path …][offset: u64, big-endian][bytes …]
```

- **The form.** The bytes after the tag are exactly the bytes after
  the tag of the [FUSE write](../../../../../08_Container%20Proxy%20Endpoints/03_fuse.mount/03_Server%20Channels/02_FUSE%20write/01_Request/) ask on a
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

and by `diverge-sdk-rs/src/container_proxy/outside/endpoints/fuse/mount/server/channel_request/write.rs`:

```rust
{{ write }}
```
