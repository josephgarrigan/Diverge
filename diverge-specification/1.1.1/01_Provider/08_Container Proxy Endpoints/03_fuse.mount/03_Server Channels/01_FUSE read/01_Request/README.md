---
summary: 'The payload of the channel request: the tag byte 0 and the request of the channel.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/fuse/mount/server/channel_request/frame.rs
  read: diverge-sdk-rs/src/container_proxy/outside/endpoints/fuse/mount/server/channel_request/read.rs
---

```text
[0][path_len: u16, big-endian][path …][offset: u64, big-endian][length: u32, big-endian]
```

- **The path.** UTF-8, `/`-separated, with no leading `/`; empty is
  the mount itself. Where the path is the last thing in the payload
  it runs to the end of the payload; where bytes or a second path
  follow it, a two-byte length precedes it.
- **`offset` and `length`.** The piece asked for: at most `length` bytes of the file, from `offset` bytes into it. Both are big-endian, after the path, which a two-byte length precedes. The server mounts with a largest read of `CHUNK_SIZE` bytes, `64 * 1024`, so `length` is at most `CHUNK_SIZE`.
- **A file mount.** For a mount of kind `file`, the path is empty.

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/fuse/mount/server/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/container_proxy/outside/endpoints/fuse/mount/server/channel_request/read.rs`:

```rust
{{ read }}
```
